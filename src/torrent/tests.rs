use super::*;
use std::time::{Duration, Instant};

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("dropall-torrent-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn classifies_inputs() {
    assert!(matches!(
        classify("magnet:?xt=urn:btih:abc"),
        Source::Magnet(_)
    ));
    assert!(matches!(
        classify("  MAGNET:?xt=urn:btih:abc "),
        Source::Magnet(_)
    ));
    assert!(matches!(
        classify("https://x.org/a/b.torrent"),
        Source::TorrentUrl(_)
    ));
    assert!(matches!(
        classify("https://x.org/a/b.TORRENT?token=1"),
        Source::TorrentUrl(_)
    ));
    assert!(matches!(
        classify("https://x.org/video.mp4"),
        Source::Other(_)
    ));
    assert_eq!(
        classify("file:///home/u/a.torrent"),
        Source::TorrentFile("/home/u/a.torrent".into())
    );
    assert!(matches!(
        classify("\"C:\\dl\\a.torrent\""),
        Source::TorrentFile(_)
    ));
    assert!(is_torrent_source("magnet:?xt=urn:btih:x"));
    assert!(!is_torrent_source("https://x.org/f.zip"));
}

#[test]
fn invalid_inputs_are_errors() {
    let dir = tmp("invalid");
    let s = Session::new(&dir.join("state"), 46101, true).unwrap();
    assert!(s.add_magnet("magnet:?foo=bar", &dir).is_err());
    std::fs::write(dir.join("bad.torrent"), b"not a torrent").unwrap();
    assert!(s.add_file(&dir.join("bad.torrent"), &dir).is_err());
    assert!(s.add_file(&dir.join("missing.torrent"), &dir).is_err());
    assert!(!version().is_empty());
}

#[test]
fn magnet_is_listed_and_survives_restart() {
    let dir = tmp("magnet");
    let state = dir.join("state");
    let hash = "0123456789abcdef0123456789abcdef01234567";
    let uri = format!("magnet:?xt=urn:btih:{hash}&dn=Example");
    {
        let s = Session::new(&state, 46102, true).unwrap();
        let h = s.add_magnet(&uri, &dir).unwrap();
        assert_eq!(h, hash);
        let snap = s.snapshot();
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].hash, hash);
        assert_eq!(snap[0].name, "Example");
        s.pause(hash);
        s.save_all();
    }
    let s = Session::new(&state, 46102, true).unwrap();
    let snap = s.snapshot();
    assert_eq!(snap.len(), 1, "torrent restored");
    assert_eq!(snap[0].hash, hash);
    s.remove(hash, false);
    assert!(s.snapshot().is_empty());
    assert!(!state.join(format!("{hash}.resume")).exists());
}

#[test]
fn two_sessions_exchange_a_file() {
    let dir = tmp("p2p");
    let seed_dir = dir.join("seed");
    let leech_dir = dir.join("leech");
    std::fs::create_dir_all(&seed_dir).unwrap();
    std::fs::create_dir_all(&leech_dir).unwrap();
    let content: Vec<u8> = (0..3_000_000u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
        .collect();
    let file = seed_dir.join("payload.bin");
    std::fs::write(&file, &content).unwrap();
    let tfile = dir.join("payload.torrent");
    make_torrent(&file, &tfile).unwrap();

    let seed = Session::new(&dir.join("s1"), 46103, true).unwrap();
    let leech = Session::new(&dir.join("s2"), 46104, true).unwrap();
    seed.set_seed_after(true);
    let h = seed.add_file(&tfile, &seed_dir).unwrap();
    let h2 = leech.add_file(&tfile, &leech_dir).unwrap();
    assert_eq!(h, h2);

    // wait for the seed to verify the existing data
    let t0 = Instant::now();
    loop {
        let s = seed.snapshot();
        if s.first()
            .map(|i| i.state == TState::Seeding)
            .unwrap_or(false)
        {
            break;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(20),
            "seed never ready: {:?}",
            s.first().map(|i| i.state)
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    // il nome provvisorio si decide prima che arrivi il primo pezzo
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(1) {
        leech.snapshot();
        std::thread::sleep(Duration::from_millis(50));
    }
    leech.add_peer(&h, "127.0.0.1", 46103);
    let t0 = Instant::now();
    let mut max_fraction = 0.0f32;
    let mut partial_seen = false;
    loop {
        // il nome definitivo arriva solo da uno `snapshot`: guardando prima di chiamarlo, il file
        // provvisorio si vede per quanto lo scambio sia veloce
        let partial = leech_dir.join("payload.bin.dropall").exists();
        let l = leech.snapshot();
        let it = &l[0];
        if partial {
            partial_seen = true;
            // nell'elenco dei file il nome resta quello vero
            assert_eq!(leech.files(&h).unwrap()[0].path, "payload.bin");
        }
        max_fraction = max_fraction.max(it.fraction());
        if it.state == TState::Finished || it.state == TState::Seeding {
            break;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(60),
            "download too slow: {:?} {:.2}",
            it.state,
            it.fraction()
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(
        partial_seen,
        "il file incompleto non aveva la sua estensione"
    );
    // il nome definitivo arriva subito dopo la verifica dell'ultimo pezzo
    let t0 = Instant::now();
    while !leech_dir.join("payload.bin").exists() && t0.elapsed() < Duration::from_secs(10) {
        leech.snapshot();
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!leech_dir.join("payload.bin.dropall").exists());
    assert!(
        seed_dir.join("payload.bin").exists(),
        "chi condivide non cambia nome"
    );
    let got = std::fs::read(leech_dir.join("payload.bin")).unwrap();
    assert_eq!(got, content, "downloaded bytes differ");
    // seed_after is off for the leech: the finished torrent gets paused, not removed
    let it = &leech.snapshot()[0];
    assert!((it.fraction() - 1.0).abs() < 1e-6);
    assert_eq!(it.total, content.len() as u64);
}

#[test]
fn hub_adds_torrent_from_url_file_and_magnet() {
    use std::io::{Read, Write};
    let dir = tmp("hub");
    let content: Vec<u8> = (0..400_000u32).map(|i| (i % 251) as u8).collect();
    let file = dir.join("data.bin");
    std::fs::write(&file, &content).unwrap();
    let tfile = dir.join("data.torrent");
    make_torrent(&file, &tfile).unwrap();
    let body = std::fs::read(&tfile).unwrap();

    // tiny HTTP server that serves the .torrent
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in listener.incoming().flatten() {
            let mut s = s;
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/x-bittorrent\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(&body);
        }
    });

    let hub = Hub::new(dir.join("state"), || {});
    let save = dir.join("save");
    hub.add_lines(
        vec![
            format!("http://127.0.0.1:{port}/files/data.torrent?x=1"),
            "magnet:?xt=urn:btih:cccccccccccccccccccccccccccccccccccccccc&dn=M".to_string(),
            "https://example.org/not-a-torrent.zip".to_string(),
        ],
        save,
    );
    let t0 = Instant::now();
    loop {
        let snap = hub.snapshot();
        let notes_ok = !hub.take_notes().is_empty() || snap.len() >= 2;
        if snap.len() == 2 && notes_ok {
            break;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(20),
            "got {} torrents",
            snap.len()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let names: Vec<String> = hub.snapshot().into_iter().map(|t| t.name).collect();
    assert!(names.iter().any(|n| n == "data.bin"), "{names:?}");
    assert!(names.iter().any(|n| n == "M"), "{names:?}");
    hub.shutdown();
}

#[test]
fn files_can_be_chosen_before_downloading() {
    let dir = tmp("choose");
    let content = dir.join("pack");
    std::fs::create_dir_all(&content).unwrap();
    std::fs::write(content.join("a.bin"), vec![1u8; 300_000]).unwrap();
    std::fs::write(content.join("b.bin"), vec![2u8; 200_000]).unwrap();
    let torrent = dir.join("pack.torrent");
    make_torrent(&content, &torrent).unwrap();
    let save = dir.join("dl");
    std::fs::create_dir_all(&save).unwrap();
    let s = Session::new(&dir.join("state"), 46110, true).unwrap();
    s.set_ask_files(true);
    let hash = s.add_file(&torrent, &save).unwrap();
    let snap = s.snapshot();
    assert!(snap[0].needs_choice, "niente è scelto: {:?}", snap[0]);
    let files = s.files(&hash).expect("elenco dei file");
    let real: Vec<_> = files.iter().filter(|f| !f.pad).collect();
    assert_eq!(real.len(), 2);
    assert!(files.iter().all(|f| !f.wanted));
    assert_eq!(real.iter().map(|f| f.size).sum::<u64>(), 500_000);
    // si sceglie solo il primo file in ordine alfabetico
    let a = files
        .iter()
        .position(|f| f.path.ends_with("a.bin"))
        .unwrap();
    let mut pick = vec![false; files.len()];
    pick[a] = true;
    assert!(s.set_files(&hash, &pick));
    // libtorrent applica le priorità sul proprio thread: si aspetta un attimo
    let start = Instant::now();
    let mut snap = s.snapshot();
    while snap[0].needs_choice && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(50));
        snap = s.snapshot();
    }
    assert!(!snap[0].needs_choice, "{:?}", snap[0]);
    assert_eq!(snap[0].total, 300_000);
}

/// Aspetta che il primo torrent soddisfi la condizione.
fn wait_for(s: &Session, what: &str, ok: impl Fn(&TorrentItem) -> bool) -> TorrentItem {
    let t0 = Instant::now();
    loop {
        let snap = s.snapshot();
        if let Some(i) = snap.first().filter(|i| ok(i)) {
            return i.clone();
        }
        assert!(
            t0.elapsed() < Duration::from_secs(40),
            "{what}: {:?}",
            snap.first()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn moved_or_deleted_files_are_not_downloaded_again() {
    let dir = tmp("spostati");
    // cartella con accenti: su Windows il controllo su disco deve trovarla lo stesso
    let save = dir.join(if cfg!(windows) { "perché" } else { "dl" });
    let seed_dir = dir.join("seed");
    std::fs::create_dir_all(&seed_dir).unwrap();
    std::fs::create_dir_all(&save).unwrap();
    let content: Vec<u8> = (0..2_000_000u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 11) as u8)
        .collect();
    let name = "ubuntu.iso";
    std::fs::write(seed_dir.join(name), &content).unwrap();
    let tfile = dir.join("x.torrent");
    make_torrent(&seed_dir.join(name), &tfile).unwrap();
    let seed = Session::new(&dir.join("s1"), 46120, true).unwrap();
    seed.set_seed_after(true);
    let hash = seed.add_file(&tfile, &seed_dir).unwrap();
    wait_for(&seed, "seed", |i| i.state == TState::Seeding);

    let state = dir.join("s2");
    let (file, partial) = (save.join(name), save.join(format!("{name}.dropall")));
    let open = || Session::new(&state, 46121, true).unwrap();
    // chi condivide è raggiungibile: se Dropall volesse riscaricare, ci riuscirebbe
    let stays_missing = |s: &Session| {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(4) {
            s.add_peer(&hash, "127.0.0.1", 46120);
            let i = s.snapshot().remove(0);
            assert_eq!(i.state, TState::Missing, "{i:?}");
            assert_eq!((i.done, i.total), (2_000_000, 2_000_000));
            assert!(!file.exists() && !partial.exists(), "riscaricato da solo");
            std::thread::sleep(Duration::from_millis(200));
        }
    };
    {
        let s = open();
        s.add_file(&tfile, &save).unwrap();
        wait_for(&s, "scaricamento", |i| {
            s.add_peer(&hash, "127.0.0.1", 46120);
            i.state == TState::Finished && file.exists()
        });
    }
    // riavvio con il file al suo posto: è ancora finito
    wait_for(&open(), "riavvio", |i| i.state == TState::Finished);

    // spostato: fermo, anche dopo un secondo riavvio
    let elsewhere = dir.join("altrove.iso");
    std::fs::rename(&file, &elsewhere).unwrap();
    stays_missing(&open());
    stays_missing(&open());

    // rimesso al suo posto: torna finito da solo
    std::fs::rename(&elsewhere, &file).unwrap();
    wait_for(&open(), "rimesso", |i| i.state == TState::Finished);

    // cancellato: torna solo se lo chiede l'utente
    std::fs::remove_file(&file).unwrap();
    let s = open();
    stays_missing(&s);
    s.resume(&hash);
    wait_for(&s, "scarica di nuovo", |i| {
        s.add_peer(&hash, "127.0.0.1", 46120);
        i.state == TState::Finished && file.exists()
    });
    assert_eq!(std::fs::read(&file).unwrap(), content);
}

#[test]
fn a_deleted_partial_file_is_not_started_again() {
    let dir = tmp("parziale");
    let (seed_dir, save) = (dir.join("seed"), dir.join("dl"));
    std::fs::create_dir_all(&seed_dir).unwrap();
    std::fs::create_dir_all(&save).unwrap();
    std::fs::write(seed_dir.join("big.bin"), vec![7u8; 6_000_000]).unwrap();
    let tfile = dir.join("big.torrent");
    make_torrent(&seed_dir.join("big.bin"), &tfile).unwrap();
    let seed = Session::new(&dir.join("s1"), 46122, true).unwrap();
    seed.set_seed_after(true);
    let hash = seed.add_file(&tfile, &seed_dir).unwrap();
    wait_for(&seed, "seed", |i| i.state == TState::Seeding);
    let state = dir.join("s2");
    let partial = save.join("big.bin.dropall");
    {
        let s = Session::new(&state, 46123, true).unwrap();
        // metà dei dati è già su disco: il torrent riparte da lì, senza nessuno da cui scaricare
        let mut half = vec![7u8; 6_000_000];
        half[3_000_000..].fill(0);
        std::fs::write(save.join("big.bin"), half).unwrap();
        s.add_file(&tfile, &save).unwrap();
        wait_for(&s, "a metà", |i| {
            i.state == TState::Downloading && i.done > 500_000 && partial.exists()
        });
        s.pause(&hash);
    }
    std::fs::remove_file(&partial).unwrap();
    let s = Session::new(&state, 46123, true).unwrap();
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(3) {
        s.add_peer(&hash, "127.0.0.1", 46122);
        let i = s.snapshot().remove(0);
        assert_eq!(i.state, TState::Missing, "{i:?}");
        assert!(i.done < i.total);
        assert!(!partial.exists());
        std::thread::sleep(Duration::from_millis(200));
    }
}
