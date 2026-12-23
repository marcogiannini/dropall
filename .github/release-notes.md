This program was written with the help of [Claude](https://claude.ai), Anthropic's AI assistant.

## Dropall — one app to download everything

Videos, music, files and torrents: paste a link, press a button, and Dropall does the rest. It works on Windows, Linux and macOS.

<p align="center">
  <img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-home.png" alt="Dropall downloading files in a queue" width="560">
</p>

### What's new
- **Title bar in your system's style** for Windows, macOS, KDE, GNOME, Cinnamon, XFCE and COSMIC, following the light or dark theme; switch back to the native bar in the settings.
- **Tools in their own windows, subscriptions and more.** Preview, file check and the like open in separate windows; a small always-on-top speed window; subscriptions to channels and playlists (only new videos), playlist video choice, subtitles and chapters, folders per channel or site, and arrow keys in the list.
- **Choose the files in a torrent.** Torrents and magnet links show their file list first and only download what you pick. Dropall also checks free disk space before downloading and skips links that are already in the list.
- **You decide about updates.** Dropall tells you when a new version is available and you choose: *Update now*, *Later* or *Skip this version*. Automatic installation is now an option in the settings.
- **Several files at once.** Choose how many files download together, and when you add several the app asks whether to start them all now or only the first and queue the rest. The list is now split into groups (Downloading, Queued, Finished, With errors).
- **Many small conveniences.** Video and music history survives restarts, interrupted downloads retry on their own, a *Check the file (SHA-256)* tool, file-name styles, a clipboard link offer, a speed limit by time of day, *Preview…* before downloading, export/import of settings, high contrast and reduced animations, and a right-click menu on the list.
- **One macOS app for every Mac.** The macOS download is now a single universal app that runs on both Apple Silicon and Intel Macs.
- **Minor UI fixes.** The details panel no longer overflows the window when a file uses many connections.
- **Sidebar in medium windows.** The sidebar with the views and the file type now also shows in medium-sized windows, and the window opens a little wider.
- **Clear history, speed and time left.** A *Clear history…* button above the list removes every finished or failed download (files stay in their folder). The *Downloading* panel shows speed and time left for each download, and hovering over the tray icon shows the same.
- **A tidier sidebar.** The file type (video and music, documents, compressed…) now sits in a collapsed section under the views: it shows the chosen type and opens with a click.
- **Choose when files start.** When you add files you can pick *Now*, *Tonight at 10 pm* or *After the others*. The list also has a *Queued* view, and the details of a file downloaded with several connections show the progress of each one.
- **A new list, “Overview”.** On the left, the views (All, In progress, Completed, With errors) and the file type (video and music, documents, compressed, programs, images, torrents); in the middle one list with search; on the right the details of the selected download. On narrow windows the views become a row of buttons.
- **Command bar and shortcuts.** Press Ctrl+K and type what you want to do (pause or resume everything, search, import a list, open the folder…). F1 lists every shortcut, Ctrl+F searches the download list.
- **Files on a web page, import and export.** Paste a page address and pick which files to download; import or export lists of links as a text file; optionally sort files into folders by type (Video, Music, Documents…).
- **Network and system.** Proxy (system, none or custom), start with the computer, portable mode (a `portable.txt` beside the program), a *Report a problem* button, and an action when all downloads finish (close, sleep or shut down, with 20 seconds to cancel).
- **Download in three steps.** The Download page now guides you: paste the link, choose what you want (just the music, the video or something else), choose the folder, then press one big button. On wide windows a *Downloading* panel on the right shows what is running.
- **A new download list, “Compass”.** A compact list on the left, and on the right the details of the selected download (status, speed, size) with its buttons. You can pick a download from the keyboard too, and on narrow windows the details move below the list.
- **Video queue.** You can add new playlists and video links while another list is still downloading: they wait as *Queued*, start by themselves one after another, and can be removed from the queue.
- **Keyboard shortcuts and a clearer start.** Ctrl+1…4 switch between the pages and Ctrl+Enter starts the download; when you change page, focus moves to its start, so keyboard and screen reader users know where they are. Under the link box a line always shows where and how the download will go (folder, format, speed limit), with a *Change* button to adjust it right there.
- **What's new after every update.** After Dropall updates itself, a window lists what changed since the version you last used. You can reopen it any time from the *What's new* button at the bottom of the page.
- **Announcements for screen readers.** Dropall now says out loud, through the screen reader, when a download finishes or fails, without you having to move to its row. In *Settings* you can choose: off, finished and errors only (the default), or also progress at 25%, 50% and 75%.
- **Clearer for screen readers.** The buttons in every row of the lists now say which download they belong to (“Pause: film-in-hd.mkv”, “More: film-in-hd.mkv”) instead of just “Pause” and “More”, and each page title is announced as a heading.
- **Several playlists at once.** Paste as many playlist links as you like: each one is downloaded in full, one after the other, into its own folder named after the playlist, and its row shows the playlist name. A link that points to a playlist (not to a single video) is downloaded whole even if *Download the whole playlist* is off.
- **Orange and black.** The dark theme is now black and charcoal with orange accents, instead of teal.
- **Notifications say Dropall.** On Windows the pop-up shown when a download finishes now carries the Dropall name and icon instead of “Windows PowerShell”.
- **Defaults in Settings, changes per download.** *Settings* now holds the default folders (video and music, files, torrents), the video and audio format, the bitrate (192 kbps by default, a good middle ground), the volume levelling with mp3rgain (track gain with clipping protection by default, album mode optional) and the speed limit. On the *Download* screen every download starts from those values and you can change the folder, format, bitrate, mp3rgain options and speed limit for that download only. Per-download speed limits apply to videos, music and files, not to torrents. Existing installations keep the bitrate they had chosen.
- **Italian wording.** The speeds in the sidebar are now labelled *Download* and *Upload* in Italian too, as people actually say.
- **Sidebar counters fixed.** The number next to *Queues* now counts the files still to download (it used to show the number of queues, which is never zero), and the one next to *Torrent* counts the torrents still downloading or sharing.
- **A new look, with a sidebar.** Dropall now has a sidebar with *Download*, *Queues*, *Torrent* and *Settings*, a calmer teal-and-orange dark theme, and a table for your downloads: one row per download with name, type, size, speed and status, a thin orange line for progress, and a **More** menu for pause, move, open folder and remove. File queues and torrent options are no longer buried in the settings.
- **Block list update fixed.** The block list could fail to refresh with “cannot rename … blocklist.part” (a bug introduced in 0.10.3); it now downloads and updates normally at every launch.
- **Cleaner uninstall on Windows.** The uninstaller now also removes the leftover copy from an update, and at the end asks whether you want to delete Dropall's settings and data too (your downloaded files are never touched).
- **More reliable updates.** Dropall now clears leftovers of earlier failed updates before downloading a new one, and when an update cannot be installed it says which step failed and on which file, instead of only “Access denied”.
- **Safer updates on Windows and macOS.** Dropall no longer drops temporary executables into the Temp folder when it updates itself, which some antivirus programs (such as Bitdefender) flagged by mistake. The old version is now simply renamed next to the program and removed at the next launch.
- **Block lists for torrents.** Dropall can refuse connections from addresses on a PeerGuardian-style block list. A public, daily-updated list is refreshed at every launch (the last saved copy is used offline); you can pick your own list or turn it off in the torrent options.
- **Same volume for all your music.** Audio downloaded as MP3 or M4A can be levelled with [mp3rgain](https://github.com/M-Igashi/mp3rgain) without re-encoding, so there is no quality loss. mp3rgain is downloaded and updated by itself at every launch, and the option sits next to the audio format.
- **A pop-up when a download finishes.** Dropall shows a system notification (Windows, macOS or Linux) when a video, file or torrent is done or has failed, even while the window is minimized to the tray. Several downloads finishing together make a single notice, and you can turn it off in *Settings*.
- **Progress right under Download.** Active downloads now sit in their own “In progress” panel just below the Download button; finished ones move to a “History” list with “All / Completed / With errors” filters.
- **A gentle legal reminder.** Once you have accepted the legal notice, Dropall shows it again every 50 launches, with a simple “Got it” button.
- **Torrents are here.** Paste a magnet link or a `.torrent` address, open a `.torrent` file from your computer (or drag it onto the window), or just click a magnet link in your browser. Dropall opens, or comes to the front if it's already running, and starts it. Torrents pick up where they left off after a restart, and you can keep sharing them afterwards. On Windows the installer can set Dropall as the app for magnet links and `.torrent` files; on Linux the menu entry does it. On macOS, use paste, the open button or drag and drop.
- **Easier copy and paste.** Ctrl+V now pastes into every link box even where it used to do nothing, and right-clicking any text box offers Cut, Copy, Paste, Select all and Clear.
- **One box for everything.** No more separate tabs for videos, files and torrents: paste any link and Dropall works out by itself whether it is a video, a file or a torrent, then shows only the options that matter. Downloads in progress and your history sit in one screen, and the settings live in their own panel. Dark interface with an orange accent and high contrast, and a new flat icon. Everything still works with screen readers.
- **Legal notice.** On first launch Dropall asks you to read and accept a short notice about responsible use (you can read it again from Settings). Dropall is a neutral tool: it hosts and distributes nothing, and you are responsible for what you download.
- **Keep downloading while it's out of the way.** Minimize Dropall and it tucks itself into the system tray; videos, files and torrents keep downloading. Click the icon to bring it back. You can turn this off in *Settings*.
- **See how far along you are.** Every progress bar now shows its percentage.
- **New name, new icon.** The program is now called Dropall.
- **Windows installer.** `Dropall-Setup-windows-x86_64.exe` installs just for you, with no administrator rights, adds a Start menu entry and an uninstaller. The portable `.exe` is still there.
- **A real download manager.** Download any file from a web link with up to 16 connections at once, line files up in queues, schedule when each queue runs, and set one speed limit for everything. You can pause and resume even after closing the app.
- **Tidier playlists.** A YouTube playlist goes into a folder with the playlist's name.
- **Updates on its own.** Dropall checks for a new version as soon as it opens, installs it and restarts, and tells you how the check went.
- **Italian or English,** following your system language.
- **Screen reader support** on Windows, macOS and Linux, a title bar that follows your system theme, and easier-to-read selected text.
- **Free software**, released under the GPL-3.0-or-later license. The libraries it uses (libtorrent, Boost, OpenSSL) are credited in the app under “Licenses & credits” and in every download.

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-home.png" alt="Downloads: list and details" width="100%"></td>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-link.png" alt="Three steps: link, format, folder" width="100%"></td>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-settings.png" alt="Settings" width="100%"></td>
  </tr>
</table>

### Downloads
- **Windows:** `Dropall-Setup-windows-x86_64.exe` (installer) or `dropall-windows-x86_64.exe` (portable)
- **Linux:** `dropall-linux-x86_64.AppImage`
- **macOS (Apple Silicon and Intel):** `Dropall-macos-universal.app.zip`

Use Dropall only for content you have the right to download and share, respecting copyright and the terms of the services you use. You are responsible for what you download. Installed copies update themselves.

### Changes in this version
