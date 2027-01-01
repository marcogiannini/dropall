# Dropall

**One app to download everything: videos, music, files and torrents.**

**English** · [Italiano](README.it.md)

<p align="center">
  <img src="docs/screenshots/en-home.png" alt="Dropall: the download list with progress, speed and details" width="860">
</p>

Dropall is a free, simple program for downloading things from the internet. Paste a link, press a button, and it does the rest:

- **Videos and music** from YouTube and Spotify, in the format and quality you choose.
- **Any file** from a web address, faster thanks to several simultaneous connections, with queues you can schedule.
- **Torrents**: paste a magnet link, open a `.torrent` file, or just click a magnet link in your browser.

> **Use it responsibly.** Dropall is a neutral tool: it hosts and distributes nothing. Download and share only content you have the right to: your own, in the public domain, under a licence that allows it, or with the owner's permission. You are responsible for what you download. See [Legal notice](#legal-notice).

It runs on **Windows, Linux and macOS**, it is small and lightweight (the Linux AppImage is about 10 MB), it speaks **Italian or English** depending on your system, and it tells you when a new version is out, leaving the choice to you.

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/en-link.png" alt="The Add download window with a video link: video or audio only, format, quality and folder" width="100%"></td>
    <td width="50%"><img src="docs/screenshots/en-files.png" alt="The Add download window with three file links: folder and when to start" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>Adding a video: only the choices that matter</sub></td>
    <td align="center"><sub>Adding several files at once</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/en-settings.png" alt="Settings for video and music" width="100%"></td>
    <td><img src="docs/screenshots/en-torrent.png" alt="Settings for torrents" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>Settings, one section at a time</sub></td>
    <td align="center"><sub>Torrents: sharing, upload limit, block list</sub></td>
  </tr>
</table>

## What's new in 0.29

- **Redesigned interface**: buttons at the top, statuses and file types on the left, a table in the middle, the details of the chosen download at the bottom.
- **Unfinished files are easy to spot**: they end in `.dropall` and get their real name only when they are whole.
- **Videos and music can be paused and resumed**, even after closing Dropall, and failed ones can be retried with a click.

The full history is on the *Releases* page, and in the app after every update.

## What it does

**Easy to use**

- **Paste and go**: press Ctrl+V anywhere on the list, or *Add*. If you have just copied a link, it is already filled in. Dropall works out by itself whether it is a video, a file or a torrent, and shows only the options that matter.
- **One list for everything**, grouped by status, with size, progress, speed and time left. Click a column to sort, type to search, filter by status or file type.
- **Act on several downloads at once** with Ctrl+click, Shift+click or Ctrl+A. Double-click opens the file, right-click shows the other commands.
- **No half files mistaken for finished ones**: `movie.mkv` is called `movie.mkv.dropall` until it is complete, torrents included. Unfinished videos stay in an `Incomplete.dropall` folder, which disappears at the end.
- **Everything from the keyboard**: F1 lists the shortcuts, Ctrl+K opens a command bar where you type what you want to do.

**Videos and music**

- Video as MP4, MKV or WebM, with the maximum quality you want (up to 4K).
- Audio as MP3, M4A (AAC), Opus, OGG Vorbis, FLAC or WAV, with a choice of bitrate.
- **Pause, resume and retry**, even after closing the app.
- **Whole playlists**, each in its own folder, or only the videos you pick in the *Preview*.
- **Subscriptions**: follow a channel or a playlist and download only the new videos.
- Subtitles, chapters, cover art and metadata inside the file.
- The same volume for all tracks with [mp3rgain](https://github.com/M-Igashi/mp3rgain), without re-encoding (MP3 and M4A).

**Any file (download manager)**

- **Several connections per file** (1 to 16): the file is split into blocks fetched in parallel. How much faster it gets depends on the server (see below).
- **Queues and schedule**: create as many queues as you like; each can start and stop by itself at the times and days you choose, even across midnight. When you add files you can also pick *Now*, *Tonight at 10 pm* or *After the others*.
- **Speed limit** for all downloads, one click away in the bottom bar, also different by time of day or for a single download.
- **All the files on a web page**: paste its address and choose which ones to download. Lists of links can be imported and exported.
- Checks free disk space first, skips links that are already in the list, retries by itself when the network drops, and can verify a file's SHA-256.
- Pause and resume still work after closing the app, when the server supports it.

**Torrents**

- Paste **magnet links** or `.torrent` addresses, **open a `.torrent` file** (from the menu, by dragging it onto the window or with "Open with"), or click a **magnet link in your browser**: Dropall opens, or comes to the front, and adds it.
- **Choose which files** of a torrent to download before it starts.
- Torrents carry on after a restart. You can keep sharing (seeding), limit the upload speed, and remove a torrent with or without its files. If you move or delete a downloaded file, Dropall does not download it again by itself.
- **Block lists** in PeerGuardian style, updated at every launch: a public one, your own, or none.
- The Windows installer can register Dropall for `magnet:` links and `.torrent` files (current user only); on Linux the desktop entry does the same. On macOS, for now, use paste, the menu or drag and drop.

**Fits into your system**

- **Title bar in your system's style**: Windows, macOS, KDE, GNOME, Cinnamon, XFCE and COSMIC, light or dark; or the native one.
- **System tray**: minimize Dropall, or close it while something is downloading, and it keeps working in the background. On Linux this uses the StatusNotifierItem standard (KDE, Xfce, Cinnamon, and GNOME with the AppIndicator extension); without a tray the window simply minimizes.
- A notification when a download finishes or fails, a small always-on-top speed window, and an action when everything is done (close, sleep or shut down, with 20 seconds to cancel).
- Proxy, start with the computer, and a portable mode (a `portable.txt` beside the program).

**It looks after itself, you stay in charge**

- **Sets itself up**: on first launch it downloads yt-dlp, ffmpeg and Deno (the JavaScript runtime yt-dlp needs for YouTube). On every launch it updates yt-dlp, mp3rgain and the torrent block list.
- **You decide about Dropall's own updates**: when a new version is out, a notice appears with *Update now*, *Later* and *Skip this version*. Nothing is installed until you choose. In *Settings › General* you can also have updates installed automatically, or turn the check off. On Linux the update works from the AppImage.

### How the download manager behaves

- It speeds up downloads only when the **server allows several connections** and its limit is
  per connection. If the server already gives you your full line speed, or does not support
  ranges, you will not go faster (Dropall then uses one connection and says so). The "up to
  500 %" that some programs advertise is a best case, not a promise.
- Some sites refuse many simultaneous connections or require a sign-in: use fewer connections.
  Links that need cookies or a login are not supported.
- The scheduler works while Dropall is **open**: if the app is closed at the scheduled time,
  nothing starts. If it is opened when the time is already inside the window, the queue starts
  right away.
- Use it only for files you have the right to download.

### How torrents behave

- BitTorrent shares data with other people: while a torrent downloads (and while it seeds, if you choose so) your
  computer uploads to others. Use the upload limit if needed, and only download content you have the right to download and share.
- Finding peers needs a working network: magnet links first look for the torrent's info through trackers and the DHT,
  which can take a little. The status shows *Fetching info* until it is found.
- The first time, your firewall or router may ask about Dropall; Dropall listens on port 6881 and tries UPnP/NAT-PMP.

### How Spotify works

Spotify encrypts its audio (DRM) and yt-dlp cannot download it. Dropall only reads the
**public data** of the link (title and artist of a track, album or playlist), then
**searches for the same track on YouTube** and downloads the audio from there. So:

- the result is the audio of the YouTube version, not the original Spotify file;
- a playlist can show at most about 100 tracks;
- if Spotify changes the structure of its public pages, reading links may stop
  working until Dropall is updated.

> Use Dropall only for content you have the right to download and in compliance with
> the copyright and terms of service of the platforms. See [Legal notice](#legal-notice).

## Installation

| System | File from the *Releases* page | Notes |
|---|---|---|
| Windows (installer) | `Dropall-Setup-windows-x86_64.exe` | **recommended**: installs for your user only (no administrator rights), adds a Start menu entry and an uninstaller, optional desktop icon; when a new version is out the app tells you and you decide; the uninstaller asks whether to delete settings and data too (downloaded files are never touched). SmartScreen may warn because it is not signed |
| Windows (portable) | `dropall-windows-x86_64.exe` | no installation: double-click and go |
| Linux | `dropall-linux-x86_64.AppImage` | `chmod +x` and double-click: on first launch Dropall adds its own entry and icon to the applications menu (updating from inside the app only works from the AppImage) |
| macOS | `Dropall-macos-universal.app.zip` (one app for both Apple Silicon and Intel) | unzip, drag into *Applications*; the first time right-click → Open (the app is not notarized). If macOS calls it "damaged": `xattr -cr /Applications/Dropall.app` |

**Package managers.** Ready-made manifests for winget, Homebrew and Flatpak are in [`packaging/`](packaging/), with the steps to publish them and to sign the code in [`docs/PACKAGING.md`](docs/PACKAGING.md); they are not in the official catalogs yet. A checklist to try Dropall on Windows, macOS and with a screen reader is in [`docs/TEST.md`](docs/TEST.md).

Data and downloaded tools are stored in:
Windows `%APPDATA%\Dropall\Dropall\data` (the installer puts the program in `%LOCALAPPDATA%\Programs\Dropall`), Linux `~/.local/share/dropall`,
macOS `~/Library/Application Support/org.Dropall.Dropall`.

## Creating a release

The Windows, Linux and macOS versions are built **on GitHub**, automatically
(`.github/workflows/release.yml`). Nothing needs to be installed on your PC.

### Preparation (once)

1. Create a repository on GitHub and upload the project (including the `.github` folder).
2. You do not need to edit `Cargo.toml`: the versions built by GitHub look for
   updates in the very repository they were built from. (Only if you build locally,
   set `repository` in `Cargo.toml` to your GitHub address.)
3. On GitHub: *Settings → Actions → General → Workflow permissions* and choose
   **Read and write permissions** (needed to create tags and releases).

### Files produced (do not rename them: automatic updates look for these names)

| File | Purpose |
|---|---|
| `Dropall-Setup-windows-x86_64.exe` | Windows installer (new installations) |
| `dropall-windows-x86_64.exe` | Windows portable, also used by automatic updates |
| `dropall-linux-x86_64.AppImage` | Linux Intel/AMD |
| `dropall-linux-aarch64.AppImage` | Linux ARM (only if the repository is public) |
| `Dropall-macos-universal.app.zip` | macOS (Apple Silicon and Intel), first installation |
| `dropall-macos-aarch64` / `dropall-macos-x86_64` | macOS, used by automatic updates |

### If something goes wrong

- **"Permission denied" or "protected branch"** in the *prepare* step: the permissions in
  step 3 of the preparation are missing, or the `main` branch is protected and does not accept
  commits from the workflow. In that case raise the version by hand and use the tag method.
- **"Process completed with exit code 126"**: a script file lost its execute permission
  during upload (zip/Windows). The workflow already runs scripts with `bash`,
  so using the latest version of the files is enough.
- **"Node.js 20 is deprecated" warnings**: they are just GitHub warnings, not errors.
- **A build fails**: open the red job and read the error (usually in the last lines),
  then fix the code. The release is never published halfway: it only goes out if Windows,
  Linux and macOS all succeed. After the fix, run again with a new version
  (if the workflow already created the tag, delete it from *Code → Tags* or use the next number).
- The **CI** workflow runs on every push and checks formatting, warnings and tests on
  all three systems, so errors show up before the release.

## Accessibility

Dropall exposes its interface to screen readers through
[AccessKit](https://github.com/AccessKit/accesskit): Narrator and NVDA on Windows,
VoiceOver on macOS, Orca on Linux. Buttons, fields, lists and progress bars have names and
roles, the link field is labelled, the download state is also spoken in words (waiting,
in progress, completed, failed) and not only shown with colour, and everything can be
reached with the keyboard (Tab / Shift+Tab, Space or Enter). Text size can be increased in
*Settings › General*. If you find something a screen reader does not read correctly,
please open an issue.

## Building locally on Windows

With Rust installed (<https://rustup.rs>) double-click `packaging\windows\build.bat`:
it creates `dropall-windows-x86_64.exe` and, if [Inno Setup 6](https://jrsoftware.org/isinfo.php) is installed,
also the installer `Dropall-Setup-windows-x86_64.exe`.

## Building from source

```bash
cargo run --release                      # run
cargo test                               # unit tests
packaging/linux/build-appimage.sh        # create the AppImage (Linux)
python3 scripts/make_icon.py             # regenerate the icons (needs Pillow)
```

Requires Rust 1.85+, **CMake**, a C++17 compiler and the **Boost** headers (the torrent engine, libtorrent, is
compiled in; OpenSSL is built from source by the `openssl-src` crate, which needs `perl` and `make`; no system
OpenSSL needed). Point `DROPALL_BOOST_ROOT` to a folder that contains `boost/`, or install the system package
(`libboost-dev`, `brew install boost`). On Windows use the *x64 Native Tools* prompt (MSVC) and a Boost source tree.
To build without torrent support (no CMake/Boost needed): `cargo build --release --no-default-features`.
If no Boost is found, the build script downloads the headers by itself (needs internet; set `DROPALL_BOOST_URL` to use a mirror).

Tests against a real yt-dlp (optional):

```bash
DROPALL_YTDLP=/path/to/yt-dlp cargo test -- --ignored
```

To force the interface language (for testing): `DROPALL_LANG=it` or `DROPALL_LANG=en`.

## Structure

| File | Purpose |
|---|---|
| `src/app.rs` | graphical interface (egui) |
| `src/downloader.rs` | builds the yt-dlp commands, reads progress, cancels |
| `src/dm.rs` | download manager engine: multi-connection, queues, scheduler, speed limit |
| `src/app/legal.rs` | legal notice window (first launch, on demand and every 50 launches) |
| `src/app/list.rs` | the top buttons, the download table and the details panel |
| `src/app/add.rs` | the Add download window |
| `src/app/shell.rs` | sidebar, menu, status bar, Queues and Settings pages |
| `src/app/home.rs` | link type detection, views and the summary of what is running |
| `src/app/icons.rs` | the icons, drawn as lines |
| `src/app/dm_tab.rs` | queues, scheduler and speed limit |
| `src/app/torrent_tab.rs` | torrent options |
| `src/torrent.rs` | Rust side of the torrent engine (session, links, `.torrent` files) |
| `native/gt.cpp` | small C++ layer over libtorrent |
| `third_party/libtorrent` | libtorrent source (BSD-3-Clause), see *License* |
| `src/tray.rs` | system tray icon |
| `src/notify.rs` | system notifications when a download finishes |
| `src/ipc.rs` | single instance: forwards magnet links and `.torrent` files to the running app |
| `src/menu.rs` | Linux: applications menu entry and icon, created by the AppImage on first launch |
| `src/tools.rs` | downloads/updates yt-dlp, Deno, ffmpeg, mp3rgain |
| `src/blocklist.rs` | torrent block lists: formats, saved copy, update at launch |
| `src/spotify.rs` | reads title/artist from Spotify links |
| `src/selfupdate.rs` | app updates |
| `src/config.rs` | saved settings |
| `src/i18n.rs` | interface language (Italian / English) |
| `docs/screenshots/` | screenshots used in this file and in the release notes |

## Common problems

- **No update notice**: read the status line in *Settings › About*.
  It says whether Dropall is already up to date, whether there is no release (or the repository
  is private: the app cannot read it, a public repository is needed), whether GitHub rate-limited
  the requests, or whether the release does not contain the file for your system. The *Check for
  Dropall updates* button in *Settings › General* repeats the check immediately.
- **"Sign in to confirm you're not a bot" / restricted videos**: in
  *Settings › General* choose the browser to take cookies from.
- **macOS**: ffmpeg is downloaded as the Intel version (it runs through Rosetta on Apple
  Silicon); if you have Homebrew (`brew install ffmpeg`) that one is used instead.
- **Linux without AppImage** (binary started by hand): it works, but the app cannot
  replace itself; it only shows the link to the new release.

## Legal notice

This section is information for users, **not legal advice**. If you need certainty about your
situation, ask a lawyer in your country.

**What Dropall is.** A free, open-source download tool. It does not host, search, index or
distribute any content, it has no catalogue, and it does not bypass DRM or other technical
protection measures. It downloads only the addresses *you* give it, using
[yt-dlp](https://github.com/yt-dlp/yt-dlp) (video and music), plain HTTP(S) (files) and
[libtorrent](https://github.com/arvidn/libtorrent) (BitTorrent).

**What is expected of you.**

- Download and share only content you have the right to: your own, in the public domain,
  under a licence that allows it (for example Creative Commons), or with the rights holder's permission.
- Respect copyright law and the terms of service of the sites you use. YouTube, Spotify and
  other platforms may forbid downloading in their terms: those terms bind you, not Dropall.
- Spotify: Dropall only reads the public data of a link (title, artist) and looks for the same
  track on YouTube. This does not make it lawful to download protected works.
- Torrents: while you download you also upload to other people, and your IP address is visible to
  the other participants. Dropall is not an anonymity service. You can limit or turn off sharing in the settings.
- Laws differ from country to country (private copy exceptions, penalties and so on). Find out what applies to you.

**What the authors do.** They do not condone copyright infringement, do not offer support for
downloading from unlawful sources, and do not add features aimed at specific piracy sites.
The software is provided “as is”, without warranty of any kind; to the extent permitted by law, the
authors are not liable for damage or legal consequences arising from its use (see the licence, sections 15 and 16).

**In the app.** On first launch you must read the notice and confirm that you will use Dropall only for
content you have the right to download; until then downloads are disabled. The notice stays available from
*Legal notice* in *Settings › About*, and it pops up again every 50 launches as a reminder.

**Rights holders.** Dropall hosts no content, so there is nothing to take down in this repository.
If you believe the code itself infringes your rights, open an issue on the repository.

## License

Dropall is free software, released under the
[GNU General Public License v3.0 or later](https://www.gnu.org/licenses/gpl-3.0.html)
(`GPL-3.0-or-later`); see `LICENSE`. You may use, study, share and modify it; if you
distribute modified versions, they must be released under the same license with their source code.

### Third-party software

The torrent feature includes [libtorrent](https://github.com/arvidn/libtorrent) 2.0 (BSD 3-Clause, © Arvid Norberg and
contributors; its source is in `third_party/libtorrent`), the Boost C++ headers (Boost Software License 1.0) and OpenSSL 3
(Apache License 2.0), all compiled into the program and compatible with the GPL-3.0-or-later. Their license
texts are in `THIRD_PARTY_LICENSES.txt`, shown in the app (*Licenses & credits*) and shipped with every download.
