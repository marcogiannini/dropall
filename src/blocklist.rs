// SPDX-License-Identifier: GPL-3.0-or-later
//! Liste di blocco per i torrent (PeerGuardian / eMule / elenchi di IP): lettura dei formati
//! di testo più diffusi, copia salvata su disco e aggiornamento da Internet a ogni avvio.
use crate::net;
use crate::tools;
use crate::tr;
use anyhow::{bail, Context, Result};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::PathBuf;

/// Raccolta pubblica (dominio pubblico) di indirizzi da bloccare, rigenerata ogni giorno:
/// organizzazioni anti-P2P, spam, malware e attacchi, in formato PeerGuardian `.p2p` compresso.
pub const DEFAULT_URL: &str =
    "https://github.com/Naunter/BT_BlockLists/raw/master/bt_blocklists.gz";

/// Intervalli di indirizzi da rifiutare. Gli IPv4 sono numeri interi, gli IPv6 16 byte.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Ranges {
    pub v4: Vec<(u32, u32)>,
    pub v6: Vec<([u8; 16], [u8; 16])>,
}

impl Ranges {
    pub fn len(&self) -> usize {
        self.v4.len() + self.v6.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn cache_path() -> PathBuf {
    tools::data_dir().join("blocklist.dat")
}

/// Legge un intervallo dall'inizio del testo: `a.b.c.d-e.f.g.h`, `a.b.c.d - e.f.g.h`,
/// `a.b.c.d/24` o un solo indirizzo. Vale anche per IPv6.
/// Indirizzo IPv4 anche con zeri iniziali ("001.002.003.004"), come scrivono le liste eMule.
fn parse_v4(s: &str) -> Option<Ipv4Addr> {
    let mut it = s.trim().split('.');
    let mut o = [0u8; 4];
    for b in &mut o {
        *b = it.next()?.parse().ok()?;
    }
    it.next().is_none().then(|| Ipv4Addr::from(o))
}

fn parse_range(s: &str) -> Option<RangeAny> {
    let s = s.trim();
    if let Some((ip, bits)) = s.split_once('/') {
        let bits: u32 = bits.trim().parse().ok()?;
        if let Some(a) = parse_v4(ip) {
            if bits > 32 {
                return None;
            }
            let mask = if bits == 0 {
                0
            } else {
                u32::MAX << (32 - bits)
            };
            let from = u32::from(a) & mask;
            return Some(RangeAny::V4(from, from | !mask));
        }
        return None;
    }
    if let Some((a, b)) = s.split_once('-') {
        let (a, b) = (a.trim(), b.trim());
        if let (Some(x), Some(y)) = (parse_v4(a), parse_v4(b)) {
            let (x, y) = (u32::from(x), u32::from(y));
            return Some(RangeAny::V4(x.min(y), x.max(y)));
        }
        if let (Ok(x), Ok(y)) = (a.parse::<Ipv6Addr>(), b.parse::<Ipv6Addr>()) {
            let (x, y) = (x.octets(), y.octets());
            return Some(RangeAny::V6(x.min(y), x.max(y)));
        }
        return None;
    }
    if let Some(a) = parse_v4(s) {
        let a = u32::from(a);
        return Some(RangeAny::V4(a, a));
    }
    if let Ok(a) = s.parse::<Ipv6Addr>() {
        return Some(RangeAny::V6(a.octets(), a.octets()));
    }
    None
}

enum RangeAny {
    V4(u32, u32),
    V6([u8; 16], [u8; 16]),
}

/// Una riga di testo, in uno qualsiasi dei formati noti. `None` per commenti e righe vuote
/// o non riconosciute (così una riga storta non butta via tutta la lista).
fn parse_line(line: &str) -> Option<RangeAny> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') || t.starts_with("//") || t.starts_with(';') {
        return None;
    }
    // eMule ipfilter.dat: "001.002.003.004 - 001.002.003.255 , 000 , nome"
    // (livello 128 o più = indirizzo consentito, quindi non va bloccato)
    if t.as_bytes()[0].is_ascii_hexdigit() {
        let mut parts = t.splitn(3, ',');
        let range = parts.next().unwrap_or("");
        if let Some(r) = parse_range(&range.replace(' ', "")) {
            if let Some(level) = parts.next() {
                if level.trim().parse::<u32>().is_ok_and(|l| l >= 128) {
                    return None;
                }
            }
            return Some(r);
        }
    }
    // PeerGuardian testo (.p2p): "nome:1.2.3.4-1.2.3.255"; il nome può contenere ':'
    if let Some(i) = t.rfind(':') {
        if let Some(r) = parse_range(&t[i + 1..]) {
            return Some(r);
        }
    }
    // IPv6: l'intervallo stesso contiene ':', si prova a ogni ':' da sinistra
    for (i, c) in t.char_indices() {
        if c == ':' {
            if let Some(r @ RangeAny::V6(..)) = parse_range(&t[i + 1..]) {
                return Some(r);
            }
        }
    }
    None
}

pub fn parse_reader<R: BufRead>(mut r: R) -> Ranges {
    let mut out = Ranges::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // i nomi possono essere in codifiche diverse: servono solo gli indirizzi
        let line = String::from_utf8_lossy(&buf);
        match parse_line(&line) {
            Some(RangeAny::V4(a, b)) => out.v4.push((a, b)),
            Some(RangeAny::V6(a, b)) => out.v6.push((a, b)),
            None => {}
        }
    }
    out
}

/// Legge un file scaricato: testo semplice, `.gz` o `.zip` (si usa il primo file contenuto).
pub fn load_file(path: &std::path::Path) -> Result<Ranges> {
    let mut f = File::open(path)?;
    let mut magic = [0u8; 2];
    let n = f.read(&mut magic)?;
    drop(f);
    let f = File::open(path)?;
    let ranges = if n == 2 && magic == [0x1f, 0x8b] {
        parse_reader(BufReader::new(flate2::read::GzDecoder::new(f)))
    } else if n == 2 && &magic == b"PK" {
        let mut zip = zip::ZipArchive::new(f)?;
        let entry = zip.by_index(0)?;
        parse_reader(BufReader::new(entry))
    } else {
        parse_reader(BufReader::new(f))
    };
    if ranges.is_empty() {
        bail!(tr!(
            "nessun intervallo di indirizzi riconosciuto nel file",
            "no address range recognised in the file"
        ));
    }
    Ok(ranges)
}

/// L'ultima lista scaricata, se c'è.
pub fn load_cache() -> Option<Ranges> {
    load_file(&cache_path()).ok()
}

/// Scarica la lista da `url` (o la legge da un percorso locale), la salva come copia e la legge.
pub fn refresh(url: &str, status: &mut dyn FnMut(String)) -> Result<Ranges> {
    let url = url.trim();
    let url = if url.is_empty() { DEFAULT_URL } else { url };
    let dest = cache_path();
    if url.starts_with("http://") || url.starts_with("https://") {
        let tmp = dest.with_extension("part");
        net::download(url, &tmp, &mut |d, t| {
            status(tr!(
                format!("Scarico la lista di blocco… {}", tools::pct(d, t)),
                format!("Downloading the block list… {}", tools::pct(d, t))
            ))
        })
        .context(tr!(
            "download della lista di blocco",
            "downloading the block list"
        ))?;
        // si tiene la nuova copia solo se è leggibile
        let ranges = load_file(&tmp);
        match ranges {
            Ok(r) => {
                fs::rename(&tmp, &dest)?;
                Ok(r)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                Err(e)
            }
        }
    } else {
        // percorso locale (anche file://)
        let p = PathBuf::from(url.strip_prefix("file://").unwrap_or(url));
        let r = load_file(&p)?;
        fs::copy(&p, &dest)?;
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Ranges {
        parse_reader(text.as_bytes())
    }

    #[test]
    fn peerguardian_lines_with_colons_in_the_name() {
        let r = parse(
            "# commento\n\
             \"Ente: Esempio\":10.0.0.1-10.0.0.255\n\
             Nome semplice:1.2.3.4-1.2.3.4\n\
             \n\
             riga storta senza intervallo\n",
        );
        assert_eq!(
            r.v4,
            vec![(0x0A00_0001, 0x0A00_00FF), (0x0102_0304, 0x0102_0304)]
        );
        assert!(r.v6.is_empty());
    }

    #[test]
    fn emule_dat_and_levels() {
        let r = parse(
            "001.002.003.000 - 001.002.003.255 , 000 , bloccato\n\
             005.005.005.005 - 005.005.005.009 , 200 , consentito\n",
        );
        assert_eq!(r.v4, vec![(0x0102_0300, 0x0102_03FF)]);
    }

    #[test]
    fn single_addresses_cidr_and_ipv6() {
        let r = parse(
            "192.168.1.5\n\
             10.0.0.0/8\n\
             Esempio v6:2001:db8::1-2001:db8::ff\n",
        );
        assert_eq!(
            r.v4,
            vec![(0xC0A8_0105, 0xC0A8_0105), (0x0A00_0000, 0x0AFF_FFFF)]
        );
        assert_eq!(r.v6.len(), 1);
        assert_eq!(r.v6[0].0[15], 1);
        assert_eq!(r.v6[0].1[15], 0xff);
    }

    #[test]
    fn reversed_ranges_are_fixed() {
        let r = parse("x:9.9.9.9-9.9.9.1\n");
        assert_eq!(r.v4, vec![(0x0909_0901, 0x0909_0909)]);
    }

    #[test]
    fn gz_and_plain_files_are_read() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("dropall-bl-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let plain = dir.join("l.txt");
        fs::write(&plain, "a:1.1.1.1-1.1.1.9\n").unwrap();
        assert_eq!(load_file(&plain).unwrap().len(), 1);
        let gz = dir.join("l.gz");
        let mut e =
            flate2::write::GzEncoder::new(File::create(&gz).unwrap(), flate2::Compression::fast());
        e.write_all(b"a:1.1.1.1-1.1.1.9\nb:2.2.2.2-2.2.2.2\n")
            .unwrap();
        e.finish().unwrap();
        assert_eq!(load_file(&gz).unwrap().len(), 2);
        let empty = dir.join("e.txt");
        fs::write(&empty, "# niente\n").unwrap();
        assert!(load_file(&empty).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Con una lista vera (`DROPALL_BLOCKLIST=/percorso/bt_blocklists.gz`): la legge tutta
    /// e la passa a libtorrent.
    #[test]
    #[ignore]
    fn real_list_loads_and_reaches_libtorrent() {
        let path = std::env::var("DROPALL_BLOCKLIST").expect("imposta DROPALL_BLOCKLIST");
        let t = std::time::Instant::now();
        let r = load_file(std::path::Path::new(&path)).unwrap();
        eprintln!("{} intervalli letti in {:?}", r.len(), t.elapsed());
        assert!(r.len() > 100_000);
        let dir = std::env::temp_dir().join(format!("dropall-blreal-{}", std::process::id()));
        let s = crate::torrent::Session::new(&dir, 0, true).unwrap();
        let t = std::time::Instant::now();
        assert!(s.set_ip_filter(&r));
        eprintln!("filtro applicato in {:?}", t.elapsed());
        assert!(s.set_ip_filter(&Ranges::default()));
        let _ = fs::remove_dir_all(&dir);
    }
}
