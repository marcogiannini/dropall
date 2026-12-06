// SPDX-License-Identifier: GPL-3.0-or-later
//! Piccoli helper HTTP (ureq 3): JSON, testo e download con avanzamento.
use crate::tr;
use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

pub const USER_AGENT: &str = concat!("Dropall/", env!("CARGO_PKG_VERSION"));

static PROXY: std::sync::RwLock<(String, String)> =
    std::sync::RwLock::new((String::new(), String::new()));

/// Imposta il proxy per le richieste di Dropall: `system` (predefinito), `none` o `custom`.
pub fn set_proxy(mode: &str, url: &str) {
    if let Ok(mut p) = PROXY.write() {
        *p = (mode.to_string(), url.trim().to_string());
    }
}

/// Applica il proxy scelto a un costruttore di agenti.
pub fn with_proxy(
    b: ureq::config::ConfigBuilder<ureq::typestate::AgentScope>,
) -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    let (mode, url) = PROXY.read().map(|p| p.clone()).unwrap_or_default();
    match mode.as_str() {
        "none" => b.proxy(None),
        "custom" if !url.is_empty() => match ureq::Proxy::new(&url) {
            Ok(p) => b.proxy(Some(p)),
            Err(_) => b,
        },
        _ => b,
    }
}

/// Opzioni di yt-dlp per il proxy.
pub fn ytdlp_proxy_args(mode: &str, url: &str) -> Vec<String> {
    match mode {
        "none" => vec!["--proxy".into(), String::new()],
        "custom" if !url.trim().is_empty() => vec!["--proxy".into(), url.trim().to_string()],
        _ => Vec::new(),
    }
}

fn agent() -> ureq::Agent {
    // ureq 3 legge da solo le variabili d'ambiente del proxy (HTTPS_PROXY...).
    with_proxy(
        ureq::Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_connect(Some(Duration::from_secs(15))),
    )
    .build()
    .into()
}

pub fn get_json(url: &str) -> Result<serde_json::Value> {
    let mut resp = agent()
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .with_context(|| {
            tr!(
                format!("richiesta a {url} fallita"),
                format!("request to {url} failed")
            )
        })?;
    Ok(resp.body_mut().read_json()?)
}

pub fn get_text(url: &str) -> Result<String> {
    let mut resp = agent()
        .get(url)
        .header("Accept-Language", "en-US,en;q=0.8")
        .call()
        .with_context(|| {
            tr!(
                format!("richiesta a {url} fallita"),
                format!("request to {url} failed")
            )
        })?;
    Ok(resp.body_mut().read_to_string()?)
}

/// Scarica `url` in `dest` (passando da un file `.part`), chiamando
/// `progress(scaricati, totali)` mentre procede.
/// Mette il file scaricato al suo posto. Se la destinazione ha già l'estensione
/// `.part` (come fa la lista di blocco) il file è già a posto: cancellarlo e
/// rinominarlo su sé stesso lo farebbe sparire.
fn finish_download(part: &Path, dest: &Path) -> Result<()> {
    if part == dest {
        return Ok(());
    }
    let _ = fs::remove_file(dest);
    fs::rename(part, dest).with_context(|| {
        tr!(
            format!(
                "non riesco a rinominare {} in {}",
                part.display(),
                dest.display()
            ),
            format!("cannot rename {} to {}", part.display(), dest.display())
        )
    })
}

pub fn download(url: &str, dest: &Path, progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).with_context(|| {
            tr!(
                format!("non riesco a creare la cartella {}", parent.display()),
                format!("cannot create the folder {}", parent.display())
            )
        })?;
    }
    let resp = agent().get(url).call().with_context(|| {
        tr!(
            format!("download di {url} fallito"),
            format!("download of {url} failed")
        )
    })?;
    let total = resp.body().content_length();
    let mut reader = resp.into_body().into_reader();

    let part = dest.with_extension("part");
    let mut file = File::create(&part).with_context(|| {
        tr!(
            format!("non riesco a scrivere il file {}", part.display()),
            format!("cannot write the file {}", part.display())
        )
    })?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    let mut last_report = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        done += n as u64;
        if done - last_report >= 256 * 1024 {
            last_report = done;
            progress(done, total);
        }
    }
    file.flush()?;
    drop(file);
    progress(done, total);
    finish_download(&part, dest)?;
    Ok(())
}

#[cfg(test)]
mod finish_tests {
    use super::*;

    #[test]
    fn destination_already_named_part_is_kept() {
        let d = std::env::temp_dir().join(format!("dropall-fin-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let f = d.join("blocklist.part");
        fs::write(&f, b"dati").unwrap();
        let part = f.with_extension("part");
        finish_download(&part, &f).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"dati");
        // caso normale: sostituisce un file già presente
        let dest = d.join("a.bin");
        fs::write(&dest, b"vecchio").unwrap();
        let part = dest.with_extension("part");
        fs::write(&part, b"nuovo").unwrap();
        finish_download(&part, &dest).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"nuovo");
        let _ = fs::remove_dir_all(&d);
    }
}
