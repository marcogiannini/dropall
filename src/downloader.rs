// SPDX-License-Identifier: GPL-3.0-or-later
//! Esecuzione dei download: costruisce la riga di comando di yt-dlp, legge
//! l'output in tempo reale e lo traduce in eventi per l'interfaccia.
use crate::config::{Config, Mode};
use crate::tr;
use crate::{spotify, tools};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub enum Event {
    Log(String),
    JobAdded {
        /// basta per riprovarlo o riprenderlo più tardi (vedi `Input::Again`)
        job: Job,
        /// cartella dei pezzi non ancora completi
        temp: PathBuf,
    },
    JobLabel {
        id: usize,
        label: String,
    },
    JobProgress {
        id: usize,
        pct: f32,
        now: Progress,
    },
    JobFinished {
        id: usize,
        ok: bool,
        detail: String,
        /// i file salvati, nell'ordine in cui sono finiti
        files: Vec<PathBuf>,
    },
    Finished,
}

/// Come sta andando un video o un brano.
#[derive(Default, Clone, Debug)]
pub struct Progress {
    pub detail: String,
    pub speed: f64,
    pub eta: Option<u64>,
    pub total: Option<u64>,
}

impl Progress {
    fn note(detail: &str) -> Self {
        Self {
            detail: detail.into(),
            ..Self::default()
        }
    }
}

/// Cartella dove yt-dlp lavora finché un download non è completo: «Incompleti.dropall» dentro la
/// cartella di destinazione, con una sottocartella per link. Nella destinazione arriva solo il file
/// finito. Lo stesso link ritrova la stessa cartella, così «Riprova» continua da dove era rimasto.
pub fn temp_dir(out_dir: &Path, target: &str) -> PathBuf {
    let hash = target.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    out_dir
        .join(format!(
            "{}.{}",
            tr!("Incompleti", "Incomplete"),
            crate::dm::PARTIAL_EXT
        ))
        .join(format!("{:08x}", hash as u32))
}

/// Cancella i pezzi di un download e, se non ce ne sono altri, la cartella che li contiene.
pub fn clean_temp(temp: &Path) {
    let inside_ours = temp
        .parent()
        .and_then(|p| p.extension())
        .is_some_and(|e| e == crate::dm::PARTIAL_EXT);
    if inside_ours {
        let _ = std::fs::remove_dir_all(temp);
        if let Some(p) = temp.parent() {
            let _ = std::fs::remove_dir(p); // riesce solo se è vuota
        }
    }
}

pub type Emit = Arc<dyn Fn(Event) + Send + Sync>;

#[derive(Clone)]
pub struct Toolset {
    pub ytdlp: PathBuf,
    pub ffmpeg_dir: Option<PathBuf>,
    pub deno: Option<PathBuf>,
    /// mp3rgain: normalizza il volume di MP3 e M4A senza ricodificarli
    pub mp3rgain: Option<PathBuf>,
}

/// Un video, una playlist o un brano da scaricare.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Job {
    pub id: usize,
    pub target: String,
    pub label: String,
    /// nome file senza estensione (brani Spotify)
    out_name: Option<String>,
    subdir: Option<String>,
    audio_only: bool,
}

impl Job {
    /// Un link così com'è stato incollato.
    pub fn link(id: usize, link: String) -> Self {
        Self {
            id,
            target: link.clone(),
            label: link,
            out_name: None,
            subdir: None,
            audio_only: false,
        }
    }
}

/// Cosa chiede l'utente: un link nuovo, o un lavoro già visto da riprendere.
#[derive(Clone, Debug)]
pub enum Input {
    Link(String),
    Again(Box<Job>),
}

/// Ferma tutto oppure solo alcuni lavori.
#[derive(Default)]
pub struct Stop {
    pub all: AtomicBool,
    pub ids: Mutex<HashSet<usize>>,
}

impl Stop {
    pub fn hit(&self, id: usize) -> bool {
        self.all.load(Ordering::Relaxed)
            || self
                .ids
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&id)
    }

    pub fn stop(&self, id: usize) {
        self.ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id);
    }
}

/// Toglie i caratteri non ammessi nei nomi file.
pub(crate) fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if "/\\:*?\"<>|%\n\r\t".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    cleaned.trim_matches('.').chars().take(150).collect()
}

pub fn run(
    inputs: Vec<Input>,
    cfg: Config,
    tools: Toolset,
    id_base: usize,
    emit: Emit,
    cancel: Arc<Stop>,
) {
    // 1) trasforma gli input in lavori (i link Spotify diventano ricerche YouTube)
    let mut jobs: Vec<Job> = Vec::new();
    let mut next = id_base;
    for input in inputs {
        let line = match input {
            Input::Link(l) => l,
            // un link Spotify fermato prima di partire va ancora letto
            Input::Again(j) if spotify::is_spotify(&j.target) => j.target,
            Input::Again(j) => {
                jobs.push(Job { id: next, ..*j });
                next += 1;
                continue;
            }
        };
        if spotify::is_spotify(&line) {
            emit(Event::Log(tr!(
                format!("Leggo il link Spotify: {line}"),
                format!("Reading Spotify link: {line}")
            )));
            match spotify::fetch(&line) {
                Ok(col) => {
                    emit(Event::Log(tr!(
                        format!(
                            "«{}»: {} brani trovati. L'audio viene cercato su YouTube.",
                            col.name,
                            col.tracks.len()
                        ),
                        format!(
                            "“{}”: {} tracks found. The audio is searched on YouTube.",
                            col.name,
                            col.tracks.len()
                        )
                    )));
                    let multi = col.tracks.len() > 1;
                    for t in col.tracks {
                        let label = if t.artist.is_empty() {
                            t.title.clone()
                        } else {
                            format!("{} – {}", t.artist, t.title)
                        };
                        let query = format!("{} {} audio", t.artist, t.title);
                        let name = sanitize(&label.replace(" – ", " - "));
                        jobs.push(Job {
                            id: next,
                            target: format!("ytsearch1:{}", query.trim()),
                            label,
                            out_name: Some(name),
                            subdir: multi.then(|| sanitize(&col.name)),
                            audio_only: true,
                        });
                        next += 1;
                    }
                }
                Err(e) => {
                    emit(Event::JobAdded {
                        temp: temp_dir(&cfg.out_dir, &line),
                        job: Job::link(next, line.clone()),
                    });
                    emit(Event::JobFinished {
                        id: next,
                        ok: false,
                        detail: format!("Spotify: {e:#}"),
                        files: Vec::new(),
                    });
                    next += 1;
                }
            }
        } else {
            jobs.push(Job::link(next, line));
            next += 1;
        }
    }
    for j in &jobs {
        emit(Event::JobAdded {
            temp: temp_dir(&cfg.out_dir, &j.target),
            job: j.clone(),
        });
    }

    // 2) esegue i lavori uno alla volta
    for mut job in jobs {
        if cancel.hit(job.id) {
            emit(Event::JobFinished {
                id: job.id,
                ok: false,
                detail: tr!("Annullato", "Cancelled").into(),
                files: Vec::new(),
            });
            continue;
        }
        // link che può essere una playlist: cartella con il nome della playlist
        if job.out_name.is_none() && job.subdir.is_none() && !looks_like_single_video(&job.target) {
            emit(Event::Log(
                tr!(
                    "Controllo se il link è una playlist…",
                    "Checking whether the link is a playlist…"
                )
                .into(),
            ));
            if let Some(title) = probe_playlist_title(&job, &cfg, &tools, &cancel) {
                let folder = sanitize(&title);
                if !folder.is_empty() {
                    emit(Event::Log(tr!(
                        format!("Playlist «{title}»: salvo i file nella cartella «{folder}»"),
                        format!("Playlist “{title}”: saving the files in the folder “{folder}”")
                    )));
                    emit(Event::JobLabel {
                        id: job.id,
                        label: tr!(format!("Playlist «{title}»"), format!("Playlist “{title}”")),
                    });
                    job.subdir = Some(folder);
                }
            }
        }
        let (ok, detail, files) = run_job(&job, &cfg, &tools, &emit, &cancel);
        emit(Event::JobFinished {
            id: job.id,
            ok,
            detail,
            files,
        });
    }
    emit(Event::Finished);
}

/// Link che indica una playlist e non un video (`/playlist?list=…`, album di YouTube Music):
/// si scarica sempre per intero, anche con la casella «intera playlist» spenta.
fn is_playlist_link(url: &str) -> bool {
    let u = url.trim().to_lowercase();
    u.contains("/playlist?") && u.contains("list=")
}

/// Link a un singolo video di YouTube, senza playlist: inutile cercare il titolo di una playlist.
fn looks_like_single_video(url: &str) -> bool {
    let u = url.trim().to_lowercase();
    if u.contains("list=") {
        return false;
    }
    u.contains("youtube.com/watch?")
        || u.contains("youtu.be/")
        || u.contains("youtube.com/shorts/")
        || u.contains("youtube.com/live/")
}

/// Chiede a yt-dlp il titolo della playlist a cui appartiene il link.
/// `None` se il link non è una playlist, o se la richiesta non riesce o va in timeout:
/// in quel caso i file vanno semplicemente nella cartella scelta.
fn probe_playlist_title(job: &Job, cfg: &Config, tools: &Toolset, cancel: &Stop) -> Option<String> {
    let mut a: Vec<String> = Vec::new();
    add(
        &mut a,
        &[
            "--flat-playlist",
            "--playlist-items",
            "1",
            "--skip-download",
            "--no-warnings",
            "--ignore-errors",
            "--print",
            "%(playlist_title|)s",
        ],
    );
    // stessa scelta del download vero: con "--no-playlist" un link video+lista è un solo video
    a.push(
        if cfg.playlist || is_playlist_link(&job.target) {
            "--yes-playlist"
        } else {
            "--no-playlist"
        }
        .into(),
    );
    if let Some(d) = &tools.deno {
        add(
            &mut a,
            &["--js-runtimes", &format!("deno:{}", d.to_string_lossy())],
        );
    }
    if !cfg.cookies_browser.is_empty() {
        add(&mut a, &["--cookies-from-browser", &cfg.cookies_browser]);
    }
    a.extend(crate::net::ytdlp_proxy_args(
        &cfg.proxy_mode,
        &cfg.proxy_url,
    ));
    a.push("--".into());
    a.push(job.target.clone());

    let mut child = tools::command(&tools.ytdlp)
        .args(&a)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(_) => return None,
        }
        if cancel.hit(job.id) || started.elapsed() > Duration::from_secs(60) {
            terminate(&mut child);
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    out.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(String::from)
}

fn add(a: &mut Vec<String>, items: &[&str]) {
    a.extend(items.iter().map(|s| s.to_string()));
}

fn build_args(job: &Job, cfg: &Config, tools: &Toolset) -> Vec<String> {
    let audio = job.audio_only || cfg.mode == Mode::Audio;
    let mut a: Vec<String> = Vec::new();

    add(
        &mut a,
        &[
            "--newline",
            "--color",
            "never",
            "--ignore-errors",
            "--no-mtime",
            "-N",
            "4",
        ],
    );
    // limite di velocità condiviso con il download manager
    if cfg.speed_limit_kbps > 0 {
        add(
            &mut a,
            &["--limit-rate", &format!("{}K", cfg.speed_limit_kbps)],
        );
    }
    // se la rete cade, yt-dlp riprova da solo, aspettando sempre un po' di più
    if cfg.retry_auto {
        add(
            &mut a,
            &[
                "--retries",
                "10",
                "--fragment-retries",
                "10",
                "--retry-sleep",
                "exp=1:30",
            ],
        );
    }
    add(&mut a, &[
        "--progress",
        "--progress-template",
        "download:GRB|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s|%(info.playlist_index)s|%(info.n_entries)s|%(info.title)s",
        "--print",
        "after_move:GRBFILE|%(filepath)s",
        "--no-quiet",
    ]);

    // cartella e nome file
    let mut dir = cfg.out_dir.clone();
    if let Some(sub) = &job.subdir {
        dir = dir.join(sub);
    }
    a.push("-P".into());
    a.push(dir.to_string_lossy().into_owned());
    // i pezzi stanno in disparte: nella cartella scelta arriva solo il file finito
    a.push("-P".into());
    a.push(format!(
        "temp:{}",
        temp_dir(&cfg.out_dir, &job.target).to_string_lossy()
    ));
    a.push("-o".into());
    a.push(match &job.out_name {
        Some(n) => format!("{n}.%(ext)s"),
        // Solo numero d'ordine (se è una playlist) e titolo. La cartella della playlist NON
        // si fa con il modello: yt-dlp trasforma ogni "/" dentro un valore in un carattere
        // innocuo, quindi finirebbe tutto nel nome del file. La sceglie Dropall (vedi
        // `probe_playlist_title`) e la passa a -P.
        None => format!(
            "{}{}",
            crate::extras::folder_prefix(&cfg.folder_by),
            crate::extras::name_template(&cfg.name_style)
        ),
    });

    if !cfg.playlist_items.trim().is_empty() {
        add(&mut a, &["--playlist-items", cfg.playlist_items.trim()]);
    }
    if !cfg.archive_file.is_empty() {
        add(&mut a, &["--download-archive", &cfg.archive_file]);
    }
    if (cfg.playlist || is_playlist_link(&job.target)) && job.out_name.is_none() {
        add(&mut a, &["--yes-playlist"]);
    } else {
        add(&mut a, &["--no-playlist"]);
    }

    if audio {
        add(
            &mut a,
            &[
                "-f",
                "bestaudio/best",
                "-x",
                "--audio-format",
                &cfg.audio_format,
            ],
        );
        if !matches!(cfg.audio_format.as_str(), "flac" | "wav") {
            add(
                &mut a,
                &["--audio-quality", &format!("{}K", cfg.audio_bitrate)],
            );
        }
        if cfg.embed_meta {
            add(&mut a, &["--embed-metadata"]);
            if matches!(cfg.audio_format.as_str(), "mp3" | "m4a" | "flac") {
                add(
                    &mut a,
                    &["--embed-thumbnail", "--convert-thumbnails", "jpg"],
                );
            }
        }
    } else {
        let res = if cfg.max_height > 0 {
            format!("res:{}", cfg.max_height)
        } else {
            "res".to_string()
        };
        let codecs = match cfg.video_container.as_str() {
            "mp4" => ",vcodec:h264,acodec:aac",
            "webm" => ",vcodec:vp9,acodec:opus",
            _ => "",
        };
        add(&mut a, &["-f", "bv*+ba/b", "-S", &format!("{res}{codecs}")]);
        add(&mut a, &["--merge-output-format", &cfg.video_container]);
        let langs = cfg.subs_langs.replace(' ', "");
        if !langs.is_empty() {
            add(
                &mut a,
                &[
                    "--write-subs",
                    "--write-auto-subs",
                    "--sub-langs",
                    &langs,
                    "--convert-subs",
                    "srt",
                ],
            );
            if cfg.subs_embed && matches!(cfg.video_container.as_str(), "mp4" | "mkv" | "webm") {
                add(&mut a, &["--embed-subs"]);
            }
        }
        if cfg.embed_chapters {
            add(&mut a, &["--embed-chapters"]);
        }
        if cfg.embed_meta {
            add(&mut a, &["--embed-metadata"]);
            if matches!(cfg.video_container.as_str(), "mp4" | "mkv") {
                add(
                    &mut a,
                    &["--embed-thumbnail", "--convert-thumbnails", "jpg"],
                );
            }
        }
    }

    if let Some(d) = &tools.ffmpeg_dir {
        add(&mut a, &["--ffmpeg-location", &d.to_string_lossy()]);
    }
    if let Some(d) = &tools.deno {
        add(
            &mut a,
            &["--js-runtimes", &format!("deno:{}", d.to_string_lossy())],
        );
    }
    if !cfg.cookies_browser.is_empty() {
        add(&mut a, &["--cookies-from-browser", &cfg.cookies_browser]);
    }
    a.extend(crate::net::ytdlp_proxy_args(
        &cfg.proxy_mode,
        &cfg.proxy_url,
    ));
    a.push("--".into());
    a.push(job.target.clone());
    a
}

fn pump(r: impl Read + Send + 'static, tx: Sender<(bool, String)>, is_err: bool) {
    std::thread::spawn(move || {
        let mut br = BufReader::new(r);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match br.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let s = String::from_utf8_lossy(&buf).trim_end().to_string();
                    if tx.send((is_err, s)).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

/// yt-dlp (PyInstaller) lancia un processo figlio: va terminato l'intero albero.
fn terminate(child: &mut Child) {
    #[cfg(windows)]
    {
        let _ = tools::command("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .output();
    }
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &child.id().to_string()])
            .output();
    }
    let _ = child.kill();
}

fn num(s: Option<&str>) -> Option<f64> {
    s.and_then(|x| x.trim().parse::<f64>().ok())
}

/// Formati che mp3rgain sa regolare senza ricodificare (MP3 e AAC/M4A).
fn normalizable(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mp3" | "m4a" | "aac"))
}

/// Argomenti di mp3rgain: guadagno per brano (ReplayGain), con limite per evitare distorsioni.
fn normalize_args(files: &[String], album: bool, clip_guard: bool) -> Vec<String> {
    let mut a: Vec<String> = vec![if album { "-a" } else { "-r" }.to_string()];
    if clip_guard {
        a.push("-k".to_string());
    }
    a.push("-q".to_string());
    a.extend(files.iter().cloned());
    a
}

/// Porta i file allo stesso volume. Un errore non rovina il download: va solo nel registro.
fn normalize(bin: &std::path::Path, files: &[String], cfg: &Config, emit: &Emit) -> bool {
    match tools::command(bin)
        .args(normalize_args(files, cfg.norm_album, cfg.norm_clip))
        .stdin(Stdio::null())
        .output()
    {
        Ok(out) => {
            for l in String::from_utf8_lossy(&out.stdout)
                .lines()
                .chain(String::from_utf8_lossy(&out.stderr).lines())
                .filter(|l| !l.trim().is_empty())
            {
                emit(Event::Log(format!("mp3rgain: {l}")));
            }
            if !out.status.success() {
                emit(Event::Log(
                    tr!(
                    "mp3rgain non è riuscito a normalizzare il volume: i file restano come sono.",
                    "mp3rgain could not level the volume: the files are left as they are."
                )
                    .into(),
                ));
            }
            out.status.success()
        }
        Err(e) => {
            emit(Event::Log(tr!(
                format!("impossibile avviare mp3rgain: {e}"),
                format!("could not start mp3rgain: {e}")
            )));
            false
        }
    }
}

fn run_job(
    job: &Job,
    cfg: &Config,
    tools: &Toolset,
    emit: &Emit,
    cancel: &Stop,
) -> (bool, String, Vec<PathBuf>) {
    let args = build_args(job, cfg, tools);
    emit(Event::Log(format!("> {}", job.label)));

    let mut cmd = tools::command(&tools.ytdlp);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return (
                false,
                tr!(
                    format!("impossibile avviare yt-dlp: {e}"),
                    format!("could not start yt-dlp: {e}")
                ),
                Vec::new(),
            )
        }
    };

    let (tx, rx) = mpsc::channel::<(bool, String)>();
    if let Some(o) = child.stdout.take() {
        pump(o, tx.clone(), false);
    }
    if let Some(e) = child.stderr.take() {
        pump(e, tx.clone(), true);
    }
    drop(tx);

    let mut last_pct = 0.0f32;
    let mut last_error: Option<String> = None;
    let mut files = 0usize;
    let mut last_file = String::new();
    let mut saved: Vec<String> = Vec::new();
    let mut title_seen = false;
    let mut cancelled = false;

    loop {
        if cancel.hit(job.id) {
            terminate(&mut child);
            cancelled = true;
            break;
        }
        let (is_err, line) = match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(x) => x,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        if let Some(rest) = line.strip_prefix("GRBFILE|") {
            files += 1;
            last_file = rest.to_string();
            saved.push(rest.to_string());
            emit(Event::Log(tr!(
                format!("Salvato: {rest}"),
                format!("Saved: {rest}")
            )));
        } else if line.starts_with("GRB|") {
            let f: Vec<&str> = line.splitn(9, '|').collect();
            let get = |i: usize| f.get(i).copied().filter(|s| *s != "NA" && *s != "None");
            let done = num(get(1));
            let total = num(get(2)).or_else(|| num(get(3)));
            if let (Some(d), Some(t)) = (done, total) {
                if t > 0.0 {
                    last_pct = (d / t).clamp(0.0, 1.0) as f32;
                }
            }
            let now = Progress {
                detail: match (get(6), get(7)) {
                    (Some(i), Some(n)) => {
                        tr!(format!("video {i} di {n}"), format!("video {i} of {n}"))
                    }
                    _ => String::new(),
                },
                speed: num(get(4)).unwrap_or(0.0),
                eta: num(get(5)).map(|e| e.max(0.0) as u64),
                total: total.map(|t| t as u64),
            };
            if let Some(title) = get(8) {
                if job.out_name.is_none() && (!title_seen || get(6).is_some()) {
                    title_seen = true;
                    emit(Event::JobLabel {
                        id: job.id,
                        label: title.to_string(),
                    });
                }
            }
            emit(Event::JobProgress {
                id: job.id,
                pct: last_pct,
                now,
            });
        } else {
            if is_err && line.starts_with("ERROR") {
                last_error = Some(line.trim_start_matches("ERROR:").trim().to_string());
            }
            if line.starts_with("[Merger]")
                || line.starts_with("[ExtractAudio]")
                || line.starts_with("[VideoConvertor]")
                || line.starts_with("[EmbedThumbnail]")
                || line.starts_with("[Metadata]")
            {
                emit(Event::JobProgress {
                    id: job.id,
                    pct: last_pct.max(0.99),
                    now: Progress::note(tr!("elaborazione…", "processing…")),
                });
            }
            emit(Event::Log(line));
        }
    }

    let status = child.wait();
    if cancelled {
        let files = saved.iter().map(PathBuf::from).collect();
        return (false, tr!("Annullato", "Cancelled").into(), files);
    }
    let success = status.map(|s| s.success()).unwrap_or(false);
    // volume uniforme: solo per l'audio, e solo se il formato lo permette
    let mut leveled = false;
    if (success || files > 0) && (job.audio_only || cfg.mode == Mode::Audio) && cfg.normalize_audio
    {
        if let Some(bin) = &tools.mp3rgain {
            let list: Vec<String> = saved.iter().filter(|f| normalizable(f)).cloned().collect();
            if !list.is_empty() {
                emit(Event::JobProgress {
                    id: job.id,
                    pct: 0.99,
                    now: Progress::note(tr!("normalizzo il volume…", "levelling the volume…")),
                });
                leveled = normalize(bin, &list, cfg, emit);
            }
        }
    }
    if success {
        clean_temp(&temp_dir(&cfg.out_dir, &job.target));
    }
    let paths: Vec<PathBuf> = saved.iter().map(PathBuf::from).collect();
    match (success, files) {
        (true, _) | (false, 1..) => {
            let name = std::path::Path::new(&last_file)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let note = if success {
                tr!("Completato", "Completed")
            } else {
                tr!("Completato in parte", "Partially completed")
            };
            let mut text = if name.is_empty() {
                note.to_string()
            } else {
                format!("{note} · {name}")
            };
            if leveled {
                text.push_str(tr!(" · volume normalizzato", " · volume levelled"));
            }
            (true, text, paths)
        }
        _ => (
            false,
            last_error.unwrap_or_else(|| {
                tr!(
                    "download non riuscito (vedi il registro)",
                    "download failed (see the log)"
                )
                .into()
            }),
            paths,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(target: &str, out_name: Option<&str>, audio_only: bool) -> Job {
        Job {
            id: 0,
            target: target.into(),

            label: target.into(),
            out_name: out_name.map(String::from),
            subdir: None,
            audio_only,
        }
    }

    fn toolset() -> Toolset {
        Toolset {
            ytdlp: "yt-dlp".into(),
            ffmpeg_dir: Some("/ff".into()),
            deno: Some("/dn/deno".into()),
            mp3rgain: None,
        }
    }

    fn has_pair(args: &[String], k: &str, v: &str) -> bool {
        args.windows(2).any(|w| w[0] == k && w[1] == v)
    }

    #[test]
    fn unfinished_pieces_stay_in_their_own_folder() {
        let out = std::env::temp_dir().join(format!("dropall-temp-{}", std::process::id()));
        let cfg = Config {
            out_dir: out.clone(),
            ..Config::default()
        };
        let t = temp_dir(&out, "https://youtu.be/a");
        let args = build_args(&job("https://youtu.be/a", None, false), &cfg, &toolset());
        assert!(has_pair(&args, "-P", &format!("temp:{}", t.display())));
        // stesso link, stessa cartella (per riprendere); link diverso, cartella diversa
        assert_eq!(t, temp_dir(&out, "https://youtu.be/a"));
        assert_ne!(t, temp_dir(&out, "https://youtu.be/b"));
        let other = temp_dir(&out, "https://youtu.be/b");
        std::fs::create_dir_all(&t).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        clean_temp(&t);
        assert!(!t.exists() && other.exists());
        clean_temp(&other);
        assert!(!other.parent().unwrap().exists());
        // una cartella qualsiasi dell'utente non si tocca
        clean_temp(&out);
        assert!(out.exists());
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn speed_limit_is_passed_to_ytdlp() {
        let mut cfg = Config::default();
        let a = build_args(&job("https://youtu.be/x", None, false), &cfg, &toolset());
        assert!(!a.contains(&"--limit-rate".to_string()));
        cfg.speed_limit_kbps = 512;
        let a = build_args(&job("https://youtu.be/x", None, false), &cfg, &toolset());
        assert!(has_pair(&a, "--limit-rate", "512K"));
    }

    #[test]
    fn sanitize_removes_forbidden_chars() {
        assert_eq!(sanitize("AC/DC: Back in Black?"), "AC DC Back in Black");
        assert_eq!(sanitize("100% <live>"), "100 live");
    }

    #[test]
    fn video_mp4_1080() {
        let cfg = Config {
            mode: Mode::Video,
            max_height: 1080,
            video_container: "mp4".into(),
            ..Config::default()
        };
        let a = build_args(&job("https://youtu.be/x", None, false), &cfg, &toolset());
        assert!(has_pair(&a, "-S", "res:1080,vcodec:h264,acodec:aac"));
        assert!(has_pair(&a, "--merge-output-format", "mp4"));
        assert!(has_pair(&a, "--js-runtimes", "deno:/dn/deno"));
        assert!(a.contains(&"--no-playlist".to_string()));
        assert_eq!(a.last().unwrap(), "https://youtu.be/x");
    }

    #[test]
    fn audio_mp3_320() {
        let cfg = Config {
            mode: Mode::Audio,
            audio_format: "mp3".into(),
            audio_bitrate: 320,
            ..Config::default()
        };
        let a = build_args(&job("https://youtu.be/x", None, false), &cfg, &toolset());
        assert!(has_pair(&a, "--audio-format", "mp3"));
        assert!(has_pair(&a, "--audio-quality", "320K"));
        assert!(a.contains(&"--embed-thumbnail".to_string()));
    }

    #[test]
    fn flac_has_no_bitrate_and_spotify_forces_audio() {
        let cfg = Config {
            mode: Mode::Video,
            audio_format: "flac".into(),
            ..Config::default()
        };
        let a = build_args(
            &job("ytsearch1:x", Some("Artist - Song"), true),
            &cfg,
            &toolset(),
        );
        assert!(has_pair(&a, "--audio-format", "flac"));
        assert!(!a.contains(&"--audio-quality".to_string()));
        assert!(has_pair(&a, "-o", "Artist - Song.%(ext)s"));
    }

    #[test]
    fn playlist_flag() {
        let cfg = Config {
            playlist: true,
            ..Config::default()
        };
        let a = build_args(
            &job("https://youtube.com/playlist?list=x", None, false),
            &cfg,
            &toolset(),
        );
        assert!(a.contains(&"--yes-playlist".to_string()));
    }

    #[test]
    fn playlist_template_has_no_playlist_name_and_folder_goes_in_path() {
        let cfg = Config {
            out_dir: "/D".into(),
            playlist: true,
            ..Config::default()
        };
        let mut j = job("https://www.youtube.com/playlist?list=PL1", None, false);
        let a = build_args(&j, &cfg, &toolset());
        let o = a.iter().position(|x| x == "-o").unwrap();
        assert_eq!(a[o + 1], "%(playlist_index&{} - |)s%(title).150B.%(ext)s");
        assert!(!a[o + 1].contains("playlist_title") && !a[o + 1].contains('/'));
        let p = a.iter().position(|x| x == "-P").unwrap();
        assert_eq!(a[p + 1], "/D");
        j.subdir = Some("La mia playlist".into());
        let a = build_args(&j, &cfg, &toolset());
        let p = a.iter().position(|x| x == "-P").unwrap();
        assert_eq!(
            PathBuf::from(&a[p + 1]),
            PathBuf::from("/D").join("La mia playlist")
        );
    }

    #[test]
    fn single_video_links_skip_the_playlist_probe() {
        for u in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?t=10",
            "https://www.youtube.com/shorts/abc123",
        ] {
            assert!(looks_like_single_video(u), "{u}");
        }
        for u in [
            "https://www.youtube.com/playlist?list=PL123",
            "https://www.youtube.com/watch?v=abc&list=PL123",
            "https://www.youtube.com/@canale/videos",
            "https://soundcloud.com/utente/sets/album",
        ] {
            assert!(!looks_like_single_video(u), "{u}");
        }
    }

    /// Playlist vera (feed RSS locale) con yt-dlp reale: cartella con il nome della playlist,
    /// file senza il nome della playlist.
    /// DROPALL_YTDLP=... DROPALL_PLAYLIST_URL=http://127.0.0.1:8768/feed.rss DROPALL_PLAYLIST_TITLE="Mix: Best/Of 2026" \
    ///   cargo test e2e_playlist -- --ignored --nocapture
    #[test]
    #[ignore]
    fn e2e_playlist_folder() {
        let (Ok(bin), Ok(url), Ok(title)) = (
            std::env::var("DROPALL_YTDLP"),
            std::env::var("DROPALL_PLAYLIST_URL"),
            std::env::var("DROPALL_PLAYLIST_TITLE"),
        ) else {
            return;
        };
        let out = std::env::temp_dir().join("dropall-e2e-playlist");
        let _ = std::fs::remove_dir_all(&out);
        let cfg = Config {
            mode: Mode::Video,
            out_dir: out.clone(),
            playlist: true,
            embed_meta: false,
            ..Config::default()
        };
        let tools = Toolset {
            ytdlp: bin.into(),
            ffmpeg_dir: None,
            deno: None,
            mp3rgain: None,
        };
        let emit: Emit = Arc::new(|e| {
            if let Event::Log(l) = e {
                println!("log: {l}");
            }
        });
        run(
            vec![Input::Link(url)],
            cfg,
            tools,
            0,
            emit,
            Arc::new(Stop::default()),
        );
        let folder = out.join(sanitize(&title));
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap_or_else(|e| panic!("cartella {folder:?} non creata: {e}"))
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        println!("{names:?}");
        assert_eq!(names.len(), 2);
        for n in &names {
            assert!(
                !n.contains("Mix") && !n.contains("Best"),
                "il nome della playlist è nel file: {n}"
            );
        }
        assert!(
            names[0].starts_with("1 - ") && names[1].starts_with("2 - "),
            "{names:?}"
        );
        // niente file fuori dalla cartella
        assert_eq!(out.read_dir().unwrap().count(), 1);
    }

    /// Verifica che un vero yt-dlp accetti tutte le combinazioni di opzioni.
    /// Uso: DROPALL_YTDLP=/percorso/yt-dlp cargo test -- --ignored
    #[test]
    #[ignore]
    fn real_ytdlp_accepts_all_args() {
        let Ok(bin) = std::env::var("DROPALL_YTDLP") else {
            return;
        };
        let mut configs = Vec::new();
        for c in ["mp4", "mkv", "webm"] {
            for h in [0, 720, 2160] {
                configs.push(Config {
                    mode: Mode::Video,
                    video_container: c.into(),
                    max_height: h,
                    playlist: h == 720,
                    ..Config::default()
                });
            }
        }
        for f in ["mp3", "m4a", "opus", "vorbis", "flac", "wav"] {
            configs.push(Config {
                mode: Mode::Audio,
                audio_format: f.into(),
                cookies_browser: String::new(),
                ..Config::default()
            });
        }
        for cfg in configs {
            let a = build_args(
                &job("http://127.0.0.1:9/none", None, false),
                &cfg,
                &toolset(),
            );
            let out = std::process::Command::new(&bin).args(&a).output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(
                !err.contains("Usage:") && !err.contains("yt-dlp: error:"),
                "argomenti rifiutati per {:?}:\n{}\n{err}",
                cfg.mode,
                a.join(" ")
            );
        }
    }

    /// Prova completa su un link diretto (senza YouTube):
    /// DROPALL_YTDLP=... DROPALL_TEST_URL=http://127.0.0.1:8765/clip.mp4 cargo test -- --ignored --nocapture
    #[test]
    #[ignore]
    fn e2e_direct_link() {
        use std::sync::Mutex;
        let (Ok(bin), Ok(url)) = (
            std::env::var("DROPALL_YTDLP"),
            std::env::var("DROPALL_TEST_URL"),
        ) else {
            return;
        };
        let out = std::env::temp_dir().join("dropall-e2e");
        let _ = std::fs::remove_dir_all(&out);
        let cfg = Config {
            mode: Mode::Video,
            out_dir: out.clone(),
            embed_meta: false,
            ..Config::default()
        };
        let tools = Toolset {
            ytdlp: bin.into(),
            ffmpeg_dir: None,
            deno: None,
            mp3rgain: None,
        };
        let events = Arc::new(Mutex::new(Vec::<String>::new()));
        let ev = events.clone();
        let emit: Emit = Arc::new(move |e| {
            ev.lock().unwrap().push(match e {
                Event::Log(l) => format!("log: {l}"),
                Event::JobAdded { job, .. } => format!("added: {}", job.label),
                Event::JobLabel { label, .. } => format!("label: {label}"),
                Event::JobProgress { pct, now, .. } => format!("progress: {pct:.2} {now:?}"),
                Event::JobFinished { ok, detail, .. } => format!("finished: {ok} {detail}"),
                Event::Finished => "done".into(),
            })
        });
        let cancel = Arc::new(Stop::default());
        let cancel_after = std::env::var("DROPALL_CANCEL_AFTER_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok());
        if let Some(ms) = cancel_after {
            let c = cancel.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                c.all.store(true, Ordering::Relaxed);
            });
        }
        run(vec![Input::Link(url)], cfg, tools, 0, emit, cancel);
        let ev = events.lock().unwrap();
        println!("{}", ev.join("\n"));
        if cancel_after.is_some() {
            assert!(
                ev.iter()
                    .any(|e| *e == format!("finished: false {}", tr!("Annullato", "Cancelled"))),
                "annullamento non riconosciuto"
            );
            // il pezzo scaricato sta in disparte, mai nella cartella accanto ai file finiti
            let names: Vec<_> = out.read_dir().unwrap().map(|e| e.unwrap().path()).collect();
            assert!(
                names
                    .iter()
                    .all(|p| p.extension().is_some_and(|e| e == crate::dm::PARTIAL_EXT)),
                "{names:?}"
            );
            return;
        }
        assert!(
            ev.iter().any(|e| e.starts_with("finished: true")),
            "download non riuscito"
        );
        assert!(
            ev.iter().any(|e| e.starts_with("progress:")),
            "nessun evento di avanzamento"
        );
        assert_eq!(out.read_dir().unwrap().count(), 1);
    }

    #[test]
    fn only_mp3_and_aac_are_levelled() {
        assert!(normalizable("/m/Brano.MP3"));
        assert!(normalizable("/m/a.m4a"));
        assert!(!normalizable("/m/a.flac"));
        assert!(!normalizable("/m/a.opus"));
        assert!(!normalizable("/m/a.mp4"));
        let a = normalize_args(&["/m/a.mp3".to_string()], false, true);
        assert_eq!(a, vec!["-r", "-k", "-q", "/m/a.mp3"]);
        let b = normalize_args(&["/m/a.mp3".to_string()], true, false);
        assert_eq!(b, vec!["-a", "-q", "/m/a.mp3"]);
    }

    #[test]
    fn playlist_links_are_told_from_videos() {
        assert!(is_playlist_link(
            "https://www.youtube.com/playlist?list=PL123"
        ));
        assert!(is_playlist_link(
            "https://music.youtube.com/playlist?list=OLAK5"
        ));
        assert!(!is_playlist_link(
            "https://www.youtube.com/watch?v=a&list=PL123"
        ));
        assert!(!is_playlist_link("https://youtu.be/abc"));
    }
    #[test]
    fn subtitles_chapters_folders_and_selection() {
        let cfg = Config {
            out_dir: "/D".into(),
            subs_langs: "it, en".into(),
            folder_by: "channel".into(),
            playlist_items: "1,3".into(),
            archive_file: "/tmp/a.txt".into(),
            ..Config::default()
        };
        let a = build_args(
            &job("https://youtube.com/watch?v=x", None, false),
            &cfg,
            &toolset(),
        );
        assert!(has_pair(&a, "--sub-langs", "it,en"));
        assert!(a.contains(&"--embed-subs".to_string()));
        assert!(a.contains(&"--embed-chapters".to_string()));
        assert!(has_pair(&a, "--playlist-items", "1,3"));
        assert!(has_pair(&a, "--download-archive", "/tmp/a.txt"));
        let o = a.iter().position(|x| x == "-o").unwrap();
        assert!(a[o + 1].starts_with("%(channel,uploader|Altro)s/"));
        // senza sottotitoli richiesti non compare nulla
        let a = build_args(
            &job("https://youtube.com/watch?v=x", None, false),
            &Config::default(),
            &toolset(),
        );
        assert!(!a.contains(&"--write-subs".to_string()));
        assert!(!a.contains(&"--playlist-items".to_string()));
    }
}
