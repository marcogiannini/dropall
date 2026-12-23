# Dropall

**One app to download everything: videos, music, files and torrents.**

**English** · [Italiano](README.it.md)

<p align="center">
  <img src="docs/screenshots/en-home.png" alt="Dropall: one box for every link and a single list of downloads" width="560">
</p>

Dropall is a free, simple program for downloading things from the internet. Paste a link, press a button, and it does the rest:

- **Videos and music** from YouTube and Spotify, in the format and quality you choose.
- **Any file** from a web address, faster thanks to several simultaneous connections, with queues you can schedule.
- **Torrents**: paste a magnet link, open a `.torrent` file, or just click a magnet link in your browser.

> **Use it responsibly.** Dropall is a neutral tool: it hosts and distributes nothing. Download and share only content you have the right to: your own, in the public domain, under a licence that allows it, or with the owner's permission. You are responsible for what you download. See [Legal notice](#legal-notice).

It runs on **Windows, Linux and macOS**, it is small and lightweight (the Linux AppImage is about 4 MB), it speaks **Italian or English** depending on your system, and it keeps itself up to date.

<table>
  <tr>
    <td><img src="docs/screenshots/en-home.png" alt="Downloads: a list on the left, the selected one in detail on the right" width="100%"></td>
    <td><img src="docs/screenshots/en-link.png" alt="Three steps: link, what you want, folder" width="100%"></td>
    <td><img src="docs/screenshots/en-settings.png" alt="Settings: default folders and formats" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>List and details</sub></td>
    <td align="center"><sub>Three steps: link, format, folder</sub></td>
    <td align="center"><sub>Torrent options and block list</sub></td>
  </tr>
</table>

## What's new

- **Keyboard shortcuts and a clearer start.** Ctrl+1…4 switch between the pages and Ctrl+Enter starts the download; when you change page, focus moves to its start, so keyboard and screen reader users know where they are. Under the link box a line always shows where and how the download will go (folder, format, speed limit), with a *Change* button to adjust it right there.
- **Download in three steps.** Paste the link, choose what you want (just the music, the video or something else), choose the folder, then press one big button. On wide windows a *Downloading* panel shows what is running.
- **A new download list, “Compass”.** A compact list on the left, and on the right the details of the selected download (status, speed, size) with its buttons.
- **Title bar in your system's style.** Windows, macOS, KDE, GNOME, Cinnamon, XFCE and COSMIC each get their own look, following the light or dark system theme; you can switch back to the native bar in the settings.
- **Tools in their own windows.** Preview, files on a web page, file check and torrent file choice open in separate system windows, like a classic download manager (you can turn this off), and a small always-on-top window shows the speed with a graph.
- **Subscriptions, subtitles and playlists you choose.** Subscribe to a channel or playlist and Dropall downloads only the new videos; pick which videos of a playlist to download from the preview; add subtitles (inside the video or separate) and chapters; sort files into one folder per channel or per site.
- **Arrow keys in the list.** Up, Down, Page Up, Page Down, Home and End move through the downloads, and the list scrolls to follow.
- **Choose the files in a torrent.** Torrents and magnet links show their file list first and only download what you pick. Dropall also checks free disk space before downloading and skips links that are already in the list.
- **You decide about updates.** Dropall tells you when a new version is available and you choose: *Update now*, *Later* or *Skip this version*. Automatic installation is now an option in the settings.
- **Several files at once.** Choose how many files download together, and when you add several the app asks whether to start them all now or only the first and queue the rest. The list is now split into groups (Downloading, Queued, Finished, With errors).
- **Many small conveniences.** Video and music history survives restarts, interrupted downloads retry on their own, a *Check the file (SHA-256)* tool, file-name styles, a clipboard link offer, a speed limit by time of day, *Preview…* before downloading, export/import of settings, high contrast and reduced animations, and a right-click menu on the list.
- **One macOS app for every Mac.** `Dropall-macos-universal.app.zip` runs on both Apple Silicon and Intel Macs.
- **Clear history, speed and time left.** A *Clear history…* button above the list removes every finished or failed download (files stay in their folder). The *Downloading* panel shows speed and time left for each download, and hovering over the tray icon shows the same.
- **A tidier sidebar.** The file type (video and music, documents, compressed…) now sits in a collapsed section under the views: it shows the chosen type and opens with a click.
- **Choose when files start.** When you add files you can pick *Now*, *Tonight at 10 pm* or *After the others*. The list also has a *Queued* view, and the details of a file downloaded with several connections show the progress of each one.
- **A new list, “Overview”.** On the left, the views (All, In progress, Completed, With errors) and the file type (video and music, documents, compressed, programs, images, torrents); in the middle one list with search; on the right the details of the selected download. On narrow windows the views become a row of buttons.
- **Command bar and shortcuts.** Press Ctrl+K and type what you want to do (pause or resume everything, search, import a list, open the folder…). F1 lists every shortcut, Ctrl+F searches the download list.
- **Files on a web page, import and export.** Paste a page address and pick which files to download; import or export lists of links as a text file; optionally sort files into folders by type (Video, Music, Documents…).
- **Network and system.** Proxy (system, none or custom), start with the computer, portable mode (a `portable.txt` beside the program), a *Report a problem* button, and an action when all downloads finish (close, sleep or shut down, with 20 seconds to cancel).
- **Video queue.** Add new playlists and video links while another list is still downloading: they wait as *Queued*, start by themselves one after another, and can be removed from the queue.
- **What's new after every update.** After Dropall updates itself, a window lists what changed since the version you last used. You can reopen it any time from the *What's new* button at the bottom of the page.
- **Announcements for screen readers.** Dropall now says out loud, through the screen reader, when a download finishes or fails, without you having to move to its row. In *Settings* you can choose: off, finished and errors only (the default), or also progress at 25%, 50% and 75%.
- **Clearer for screen readers.** The buttons in every row of the lists now say which download they belong to (“Pause: film-in-hd.mkv”, “More: film-in-hd.mkv”) instead of just “Pause” and “More”, and each page title is announced as a heading.
- **Several playlists at once.** Paste as many playlist links as you like: each one is downloaded in full, one after the other, into its own folder named after the playlist, and its row shows the playlist name. A link that points to a playlist (not to a single video) is downloaded whole even if *Download the whole playlist* is off.
- **Orange and black.** The dark theme is now black and charcoal with orange accents, instead of teal.
- **Notifications say Dropall.** On Windows the pop-up shown when a download finishes now carries the Dropall name and icon instead of “Windows PowerShell”.
- **Defaults in Settings, changes per download.** *Settings* now holds the default folders (video and music, files, torrents), the video and audio format, the bitrate (192 kbps by default, a good middle ground), the volume levelling with mp3rgain (track gain with clipping protection by default, album mode optional) and the speed limit. On the *Download* screen every download starts from those values and you can change the folder, format, bitrate, mp3rgain options and speed limit for that download only. Per-download speed limits apply to videos, music and files, not to torrents. Existing installations keep the bitrate they had chosen.
- **A new look, with a sidebar.** Dropall now has a sidebar with *Download*, *Queues*, *Torrent* and *Settings*, a calmer teal-and-orange dark theme, and a table for your downloads: one row per download with name, type, size, speed and status, a thin orange line for progress, and a **More** menu for pause, move, open folder and remove. File queues and torrent options are no longer buried in the settings.
- **Block lists for torrents.** Dropall can refuse connections from the addresses on a PeerGuardian-style block list (anti-P2P organisations, spam, malware and attack sources). A public, daily-updated list is loaded when the app starts and refreshed from the Internet at every launch; if you are offline it uses the last saved copy. You can choose your own list (an address or a file in `.p2p`, eMule `ipfilter.dat` or plain IP format, also `.gz` or `.zip`) or turn it off in the torrent options.
- **Same volume for all your music.** When you download audio as MP3 or M4A, Dropall can level the volume of every track with [mp3rgain](https://github.com/M-Igashi/mp3rgain), without re-encoding, so there is no quality loss. mp3rgain is downloaded and updated by itself at every launch, like yt-dlp. It can be turned off next to the audio format.
- **A pop-up when a download finishes.** Dropall shows a system notification (a toast on Windows, a banner in the Notification Center on macOS, a desktop notification on Linux) when a video, file or torrent is done, or has failed, even while the window is minimized to the tray. If several finish together you get a single notice. You can turn it off with *Notify me when a download is finished* in *Settings*.
- **Progress right under Download.** Active downloads now sit in their own “In progress” panel just below the Download button, and finished ones move to a “History” list with *All / Completed / With errors* filters.
- **A gentle legal reminder.** After you have accepted the legal notice, Dropall shows it again every 50 launches, with a simple “Got it” button.
- **Torrents have arrived.** Torrents work like everything else: paste magnet links or `.torrent` addresses, open `.torrent` files from your computer (or drag them onto the window), or click a magnet link in your browser and Dropall takes care of it. Powered by [libtorrent](https://github.com/arvidn/libtorrent).
- **Keep downloading while it's out of the way.** Minimize Dropall and it tucks itself into the system tray; videos, files and torrents keep downloading.
- **You always know how far along you are:** every progress bar now shows its percentage.
- **One box for everything.** No more separate tabs for videos, files and torrents: paste any link and Dropall works out by itself whether it is a video, a file or a torrent, then shows only the options that matter. Downloads in progress sit right under the Download button, with a history of finished ones below.
- **A dark, flat look.** Dark interface with an orange accent and high contrast, a new flat icon, and everything still works with screen readers.
- **Legal notice.** On first launch Dropall asks you to read and accept a short notice about responsible use; you can read it again any time from *Settings → About*. See [Legal notice](#legal-notice).
- **A new name and icon:** the program is now called Dropall.
- **Windows installer** (`Dropall-Setup-windows-x86_64.exe`): installs for your user only, with no administrator rights, adds a Start menu entry and an uninstaller. The portable `.exe` is still there.
- **Download manager** for any `http(s)` file: up to 16 connections per file, queues, a scheduler, and a speed limit that you can share across everything.
- **Playlists** are saved in a folder named after the playlist.
- **Automatic updates** at startup, with a line telling you how the check went. On Windows and macOS the old version is just renamed next to the program (`.old`) and deleted on the next launch: no temporary executables in `Temp`, which some antivirus programs flagged by mistake.
- **Screen reader support** on Windows, macOS and Linux, a title bar that follows your system theme, and clearer selected text.

## What it does

**Videos and music**

- Video as MP4, MKV or WebM, with the maximum quality you want (up to 4K).
- Audio as MP3, M4A (AAC), Opus, OGG Vorbis, FLAC or WAV, with a choice of bitrate.
- Paste several links at once (one per line) and choose where to save the files.
- Playlists go into a folder named after the playlist, with files called `1 - Title.mp4`, `2 - Title.mp4`…
- Cover art and metadata are embedded in the files.
- A queue with live progress, a percentage on every bar and a **Cancel** button.

**Any file (download manager)**

- **Several connections per file** (1 to 16): the file is split into blocks fetched in parallel. How much faster it gets depends on the server (see below).
- **Queues**: create as many as you like. Each one downloads its files one after the other, in the order of the list; you can move, pause, resume, retry and remove items.
- **Scheduler**: a queue can start and stop by itself at the times and days you choose, even across midnight.
- **Speed limit**: one cap for all downloads (video and music too), so other people can use the network.
- Pause and resume still work after closing the app, when the server supports it.

**Torrents**

- Three ways to add a torrent: paste **magnet links** or `.torrent` addresses (one per line); **open a `.torrent` file** with the button, by dragging it onto the window or with "Open with"; or click a **magnet link in your browser**: Dropall opens, or comes to the front if it is already running, and adds it.
- Torrents carry on after a restart. You can keep sharing (seeding) after the download, limit the upload speed (the download limit is the shared one) and remove a torrent with or without its files.
- The Windows installer can register Dropall for `magnet:` links and `.torrent` files (current user only); on Linux the desktop entry does the same. On macOS, for now, use paste, the open button or drag and drop.

**System tray**

- With the option in *Settings* (on by default), minimizing hides Dropall in the notification area while everything keeps downloading. Closing the window while something is downloading does the same. Click the icon to bring the window back; its menu has *Show* and *Quit*.
- On Linux this uses the StatusNotifierItem standard (KDE, Xfce, Cinnamon, and GNOME with the AppIndicator extension). If your desktop has no tray, the window simply minimizes.

**It looks after itself**

- **Sets itself up**: on first launch it downloads yt-dlp, ffmpeg and Deno
  (the JavaScript runtime yt-dlp needs for YouTube); on every launch it checks
  whether a newer yt-dlp exists and updates it. The same goes for mp3rgain and for the torrent
  block list.
- **Updates itself**: on every launch, right away (without waiting for the rest), it looks at the
  latest GitHub release and, if it is newer, downloads it, replaces the app and restarts it.
  The *Settings* page always tells you how the check went.
  On Linux it works from the AppImage; it can be turned off in the advanced options.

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
| Windows (installer) | `Dropall-Setup-windows-x86_64.exe` | **recommended**: installs for your user only (no administrator rights), adds a Start menu entry and an uninstaller, optional desktop icon; the app updates itself afterwards; the uninstaller asks whether to delete settings and data too (downloaded files are never touched). SmartScreen may warn because it is not signed |
| Windows (portable) | `dropall-windows-x86_64.exe` | no installation: double-click and go |
| Linux | `dropall-linux-x86_64.AppImage` | `chmod +x` and double-click (auto-update only works from the AppImage) |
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
the advanced options. If you find something a screen reader does not read correctly,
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
| `src/app/home.rs` | Download page: the smart link box, filters and the lists of downloads in progress and history |
| `src/app/shell.rs` | sidebar and the Queues, Torrent and Settings pages |
| `src/app/table.rs` | the download table: columns, progress line, row buttons |
| `src/app/dm_tab.rs` | file rows, queues, scheduler and speed limit |
| `src/app/torrent_tab.rs` | torrent rows and options |
| `src/torrent.rs` | Rust side of the torrent engine (session, links, `.torrent` files) |
| `native/gt.cpp` | small C++ layer over libtorrent |
| `third_party/libtorrent` | libtorrent source (BSD-3-Clause), see *License* |
| `src/tray.rs` | system tray icon |
| `src/notify.rs` | system notifications when a download finishes |
| `src/ipc.rs` | single instance: forwards magnet links and `.torrent` files to the running app |
| `src/tools.rs` | downloads/updates yt-dlp, Deno, ffmpeg, mp3rgain |
| `src/blocklist.rs` | torrent block lists: formats, saved copy, update at launch |
| `src/spotify.rs` | reads title/artist from Spotify links |
| `src/selfupdate.rs` | automatic app updates |
| `src/config.rs` | saved settings |
| `src/i18n.rs` | interface language (Italian / English) |
| `docs/screenshots/` | screenshots used in this file and in the release notes |

## Common problems

- **Automatic update does not start**: read the status line in *Settings → Tools*.
  It says whether Dropall is already up to date, whether there is no release (or the repository
  is private: the app cannot read it, a public repository is needed), whether GitHub rate-limited
  the requests, or whether the release does not contain the file for your system. The *Check for
  Dropall updates* button in the advanced options repeats the check immediately. After an
  update the app restarts once and does not update again in that run, to avoid loops.
- **"Sign in to confirm you're not a bot" / restricted videos**: in
  *Advanced options* choose the browser to take cookies from.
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
*Legal notice* in *Settings → About*, and it pops up again every 50 launches as a reminder.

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
