<img src="crates/sluice-app/assets/app-icon/sluice.svg" width="96" alt="Sluice icon">

# Sluice

A fast, calm SFTP, FTPS and FTP client for Windows 11, written in Rust with
[GPUI](https://www.gpui.rs/). No web view, no JavaScript.

**[Download the latest release](https://github.com/kiranfin/Sluice/releases/latest)**

![Sluice with the local folder on the left and the server folder on the right, marking new and changed files](.github/screenshots/main.png)

## Features

- **Side by side.** The local and the server folder next to each other. Files are marked as new,
  changed or newer on the server.
- **Upload what changed.** One button sends everything that is new or changed and never replaces a
  newer file on the server.
- **Folders at hand.** A server links as many folder pairs as you need, the star in the path bar
  keeps folders, and "Copy web address" gives you the address of a file on your website.
- **Move and go back.** Drop a file on a folder to move it there and take it back with one
  click. The side buttons of the mouse, or Alt+Left and Alt+Right, go through the folders you
  have seen.
- **Mark like in the Explorer.** Pull a frame over the rows, with Ctrl or Shift on top of what
  is selected. The icon and the name carry a file, everything else marks.
- **Find and copy.** Ctrl+F filters a list, typing jumps to a name, and the right click menu copies
  the path of a file or, under "Advanced", the `scp` command that fetches it.
- **Compare whole folders.** "Compare" (F6) looks through both folders with everything inside
  them and lists what is new, changed, newer on the server or only there. You tick what to upload,
  and what only the server has is deleted only after a question.
- **See what differs** between your version of a text file and the one on the server, side by side
  or below each other.
- **Earlier versions.** Before an upload replaces a server file, its old content is kept on this PC
  and can be compared and restored.
- **Rights on the server.** "Permissions …" sets who may read, write and run, for one entry or
  many, and after an extra tick for everything inside folders. Links are left alone.
- **SFTP, FTPS and FTP,** several connections at once in tabs.
- **Logins the way your server wants them.** A password, a key file or a key held by the Windows
  OpenSSH agent or Pageant, also followed by a one-time code. After a code, files, transfers and
  the terminal share that connection, so it is asked only once.
- **Servers behind a server.** "Connect through" reaches an SFTP server through another saved one,
  also through several in a row. Each one on the way is checked and logged in to on its own.
- **Reliable transfers.** Files and folders in both directions, by button or drag and drop, with a
  queue, retry and resume. An upload replaces its target only once it is complete. Where getting
  the connection back takes a new login, the transfers wait for it. Sluice shows speed and time
  left, and Windows tells you when a long queue ends while you do something else.
- **Holds on when the line breaks.** After a lost connection the lists are read again over a new
  one, and a saved file that could not go up is sent once the connection is back. Connecting and
  slow folders can be cancelled, and folders with tens of thousands of files stay usable.
- **Edit files** inside Sluice, with syntax colors, search and replace, on the server and on
  this PC. Ctrl+S uploads a server file or writes a local one, and a file of a linked folder can
  be saved and uploaded at once. Sluice asks first if the file has changed in the meantime, and
  unsaved text survives a crash. Several files open as tabs, and the editor can be put away
  while you go on working. An editor of your own works too.
- **Look at pictures** without downloading them by hand. A double click shows PNG, JPEG, GIF,
  WebP, SVG and ICO, on this PC and on the server, and the arrow keys lead through the folder.
  Very large pictures are refused instead of filling the memory.
- **SSH terminal** for SFTP servers, below the files, beside them or in a window of its own.
  "Open terminal here" starts it in the folder you are looking at.
- **Server commands.** An SFTP server keeps commands of your own, such as a build or emptying a
  cache. They start from the menu "Server" or the search (Ctrl+K), show their output below the
  files and can be stopped. One of them can follow uploads, once all of them have arrived.
- **Upload on save.** While a server is connected, a file saved in a linked folder goes up by
  itself, whichever program saved it. It never replaces a file that is newer on the server, sends
  nothing when more than 50 files change at once, and deletes nothing there.
- **Follow logs.** "View log" shows a log file of an SFTP server live in a tab below the
  files. Errors and warnings stand out, the lines can be filtered and held still.
- **Work on files of root.** With `sudo`, a file that only root may read or write is opened,
  saved and followed. The password is asked once per connection and kept in memory only.
- **Search on the server.** Ctrl+Shift+F looks through a server folder by name or in the contents
  of files, without downloading anything. Hits lead to the folder or open the file at the line.
- **Archives on the server.** `.zip` and `.tar.gz` files are unpacked and packed where they are.
  Sluice reads the list first, refuses an archive that would write outside its folder and never
  replaces anything.
- **Live servers stand out.** Mark a server as "Live server" and it gets a red edge. Sluice then
  asks before "Upload all", uploads from a comparison, deleting and every command. Such a
  server has no upload on save, and a command after uploads only runs when you click it.
- **Safe by default.** Passwords stay in the Windows Credential Manager, unknown or changed server
  keys and certificates have to be confirmed, and files deleted on this PC go to the recycle bin.
- **Made to fit.** Nine color schemes plus your own, any accent color, changeable shortcuts and a
  search for files, servers and commands (Ctrl+K).
- **Without a mouse.** Everything can be done with the keyboard. F1 lists every key.
- **Read aloud.** A screen reader reads rows, questions and the status bar, and every button and
  field has a name. Sluice cannot announce news by itself yet, the UI toolkit offers no way.
- **Servers in order.** Put them into groups that fold away, or duplicate one that is almost
  the same.
- **Stays current.** At the start Sluice looks for a newer release, shows what changed and
  installs it when you say so, after checking its signature.
- **German and English.** Sluice speaks the language of Windows, German there and English
  everywhere else. The settings can fix either one.
- **Your servers come with you.** "Import servers …" offers the saved servers of FileZilla and
  the hosts of `~/.ssh/config`, with their key files and jump hosts. Both are only read.

### Comparing whole folders

![The comparison of two folders with a tick on every new and changed file](.github/screenshots/compare.png)

### What differs

![A style sheet with the server version on the left and the version of this PC on the right](.github/screenshots/diff.png)

### Built-in editor

![Several server files open as tabs in the built-in editor](.github/screenshots/editor.png)

### A look at pictures

![A picture on the server in the preview, without downloading it by hand](.github/screenshots/preview.png)

### SSH terminal

![The SSH terminal below the two file lists](.github/screenshots/terminal.png)

### Server commands, here on a live server

![The output of a build command below the file lists of a server marked as live](.github/screenshots/commands.png)

### A live log

![A server log below the file lists, with errors and warnings marked](.github/screenshots/log.png)

### Search on the server

![Hits for a word in the files of a server folder, grouped by file](.github/screenshots/server-search.png)

### Search, here in the light color scheme

![The search over files, servers and commands in the light color scheme](.github/screenshots/light-search.png)

## Install

Every [release](https://github.com/kiranfin/Sluice/releases) has `Sluice-<version>-setup.exe`,
which installs for the current user without administrator rights, and
`Sluice-<version>-portable.exe`, which runs as it is. Neither is signed, so Windows SmartScreen
asks before the first start ("More info", "Run anyway"). To check that a
download arrived unchanged, compare its hash with the one in `SHA256SUMS.txt` of the release:

    Get-FileHash .\Sluice-<version>-setup.exe -Algorithm SHA256

From 1.1.0 on, the installed program updates itself. It offers a newer release at the start,
loads the installer, checks that `SHA256SUMS.txt` is signed with the key built into Sluice and
that the installer is the one listed there, then closes, installs and opens again. The portable
program only tells you and opens the release page. "Check for updates" under "Help" looks at
once.

## Build from source

    cargo run -p sluice-app

The toolchain in `rust-toolchain.toml` is installed automatically by rustup.

## Test

    cargo nextest run --workspace

Use [nextest](https://nexte.st/) and not `cargo test`, which runs tests side by side in one
program where the spoken language is one for all of them. Tests against servers need Docker, see [tests/servers/README.md](tests/servers/README.md).

## Your data

Sluice keeps its server list, the trusted server keys and certificates, the settings, the open
tabs, a record of past transfers, your color schemes, copies of the files being edited and a log in
`%APPDATA%\Sluice`. Passwords are in the Windows Credential Manager under "Sluice". Set
`SLUICE_DATA_DIR` to use another folder. One-time codes are never saved, and for a login with the
SSH agent Sluice keeps neither a key nor a password.

Server commands are saved readable in the server list, so put no passwords into them. What they
write is kept in memory only, never in a file or the log. The same goes for the lines of a
followed log, the hits of a search on the server and the password of `sudo`.

Following logs, `sudo`, searching in contents and archives need an SFTP server whose login runs
commands. Sluice uses the programs that are there (`tail`, `find`, `grep`, `sudo`, `tar`, `zip`
and `unzip`) and installs nothing. Over FTP and FTPS, names can still be searched.

Before an upload replaces a file on a server, Sluice copies the old content to `versions` in that
folder and lists it in `versions.json`. These are plain, unencrypted copies. Switch this off for a
server whose files hold passwords or keys, or altogether in the settings, where "Delete all" also
removes what has been kept.

At each start Sluice asks `api.github.com` for the latest release of this project. The request
carries no account, token or data about you beyond what any web request shows, such as your IP
address. Switch it off under Settings, Updates. An installer that is loaded for an update lies in
`updates` in the data folder until the next start.

For its Windows messages Sluice writes one registry key,
`HKCU\Software\Classes\AppUserModelId\kiranfin.Sluice`. Uninstalling removes it; the portable
program leaves it.

## Color schemes of your own

A file `themes/<name>.json` in the data folder is a scheme called `<name>`. It names the built-in
scheme it starts from (`graphit`, `aubergine`, `hell`, `mitternacht`, `wald`, `espresso`,
`schwarz`, `sand` or `nebel`) and the colors that differ:

    { "base": "graphit", "bg": "#0B120D", "panel": "#111A14" }

"New from this one" under Settings, Appearance writes such a file with every color in it. The
names are those of `crates/sluice-app/themes/graphit.json`.

## More

- [CHANGELOG.md](CHANGELOG.md): what changed in each version.
