This program was written with the help of [Claude](https://claude.ai), Anthropic's AI assistant.

## Dropall — one app to download everything

Videos, music, files and torrents: paste a link, press a button, and Dropall does the rest. It works on Windows, Linux and macOS.

<p align="center">
  <img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-home.png" alt="Dropall downloading files in a queue" width="560">
</p>

### What's new in 0.29.2
- **Torrents: moved or deleted files stay that way.** Dropall used to download them again by itself on the next start. Now the torrent stays stopped and says "Moved or deleted"; if you want the file back, use *Download again*.
- **New icon.** A drop with the download arrow, easier to recognise even when it is small.
- **Icons for Dropall's files, on Windows and Linux.** `.torrent` files and unfinished downloads (`.dropall`) now have their own. On Windows, if you update from inside the app, run the new installer once to get them; on Linux, `.torrent` files keep your theme's icon if it has one.

### What's new in 0.29.1
- **Linux: Dropall adds itself to the applications menu.** On first launch the AppImage creates its own entry and icon. If you move the file the entry is updated; if you remove it, it does not come back.
- **Linux: "Start Dropall with the computer" now works with the AppImage.** If you had already turned it on, it fixes itself.

### What's new in 0.29.0
- **Redesigned interface.** Buttons to add, resume, pause, remove and open the folder at the top; statuses and file types on the left; a table with size, progress, speed and time left in the middle; the details of the chosen download at the bottom. Paste a link anywhere with Ctrl+V, choose several downloads at once, sort by any column, double-click to open.
- **Unfinished files are easy to spot.** They end in `.dropall` (for example `movie.mkv.dropall`) and get their real name only when they are whole, torrents included. Unfinished videos stay in an `Incomplete.dropall` folder.
- **Pause and resume videos and music,** even after closing Dropall, and retry failed ones with a click.
- **Settings in sections,** and the speed limit one click away in the bottom bar.

### What Dropall does
- **Videos and music** from YouTube and Spotify: format, quality, playlists, subscriptions to channels, subtitles, chapters, the same volume for every track.
- **Any file**, with up to 16 connections, queues, a schedule and a speed limit.
- **Torrents and magnet links**, choosing which files to download, with an optional block list.
- **Updates only when you want them.** A notice tells you when a new version is out, and you choose: *Update now*, *Later* or *Skip this version*.
- **Screen reader support** on Windows, macOS and Linux; Italian or English, following your system. Free software, GPL-3.0-or-later.

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-home.png" alt="The download list with the details of the chosen one" width="100%"></td>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-link.png" alt="The Add download window" width="100%"></td>
    <td><img src="https://raw.githubusercontent.com/marcogiannini/dropall/main/docs/screenshots/en-settings.png" alt="Settings" width="100%"></td>
  </tr>
</table>

### Downloads
- **Windows:** `Dropall-Setup-windows-x86_64.exe` (installer) or `dropall-windows-x86_64.exe` (portable)
- **Linux:** `dropall-linux-x86_64.AppImage`
- **macOS (Apple Silicon and Intel):** `Dropall-macos-universal.app.zip`

Use Dropall only for content you have the right to download and share, respecting copyright and the terms of the services you use. You are responsible for what you download. Installed copies tell you when a new version is out, and you decide when to update.

### Changes in this version
