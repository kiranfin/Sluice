# Sluice: product brief

## Summary

Sluice is a fast, calm SFTP, FTPS and FTP client for Windows 11. It replaces FileZilla in daily
work. It is safe by default and customisable. It is built for a single user.

## User

Kiran, a developer who maintains a few servers (all of them currently SFTP) and uploads web
projects and configuration files to them, usually from a desktop PC in a dark room.

## Core flows

1. Pick a server, see the local and the remote folder side by side, and see what changed.
2. Upload everything that is new or changed with one click, safely.
3. Open a server file in the editor, save, and have it uploaded.
4. Run a command in an SSH terminal next to the files.

## Platform

Windows 11 desktop, pure Rust, GPUI with GPUI Kit.

## In 1.0

SFTP, FTPS, FTP. Login by password or key file. Two columns with comparison. Transfer queue.
Edit files with upload on save. SSH terminal. FileZilla import. Tabs for several connections.
Search (Ctrl K). Themes, accent, row height, font, layout and shortcuts.

## Not in 1.0

Installer, signing, auto update, macOS and Linux, cloud storage, two way sync, permission
editor, jump hosts, port forwarding, SSH agent.

## Behaviour that must be right

### Window and tabs

- Servers are managed in a dialog over the file lists.
- Each tab holds one connection. The tabs of the last time open again at start and connect only
  when asked to.
- File rows are 26 px high unless changed in the settings.
- The server list can be hidden or folded into a column of icons. The two file lists keep their
  proportion when the window changes size.

### Search, shortcuts and color schemes

- Strg+K searches the files of the two folders on screen, the saved servers and the commands.
  Every typed word has to be in the name; names that begin like the query come first.
- Shortcuts can be changed. Keys that move through the app (Esc, Enter, arrows), those of text
  fields and copy and paste stay as they are. A letter only counts together with Ctrl.
- A color scheme of one's own is a file in `themes/` that starts from a built-in one and names
  the colors that differ. A file with an unknown name in it is not used and is reported.
- The accent follows the color scheme, is blue or peach, or any color from a color wheel. Main
  buttons show the chosen color as it is, with black or white text. Focus rings, progress bars
  and icons move its lightness until it has a contrast of 4.5:1 on the panels.

### Comparison ("Neu", "Geändert")

- Each server profile links one local and one remote folder. Only the folder pair on screen is
  compared, by size and modified time (2 second tolerance). The pair means these two folders
  and everything at the same place below them. The two columns move on their own: going into a
  folder in one never moves the other, and the comparison shows while both are at the same
  place. A server without a pair offers to link the two folders on screen.
- The back button of the mouse goes one folder up in the column under the pointer, like
  Backspace does in the active one.
- Uploads and downloads keep the file time. Where a server cannot set times, Sluice remembers
  the result of its last transfer.
- If the server file is newer it gets its own mark ("Server neuer") and is never part of
  "Alle hochladen".
- Missing folders count as "Neu". Subfolder contents are compared when they are opened.
- `.git`, `node_modules` and `.env*` are ignored by default, editable per server.

### Transfers

- Write to a temporary file next to the target, check the size, then rename. An aborted upload
  never leaves a broken live file. If the folder does not allow this, ask before writing
  directly.
- Resume after a lost connection, retry with growing pauses, cancel at any time. Existing
  permissions are kept.

### Edit on the server

- Download into a folder of its own below the data folder, open in the chosen editor, watch for
  saves, upload. Without a chosen editor, plain text files open with the Windows file
  association and everything else with the Windows editor, so that no server file is ever run.
- Before each upload check whether the server file changed in the meantime. If so, ask:
  overwrite, keep both, or cancel.
- If an upload fails, the local copy stays and the bar says so. Leftovers from a crash are
  offered on the next start. A copy is only deleted without asking when the server has all of it.
- An edit belongs to its server, not to a tab. Closing or disconnecting the last tab of that
  server asks first and then stops uploading.

### Terminal

- One shell per tab. It starts when first opened, in the home folder of the account, and runs on
  while another tab is in front.
- Its place is below the files, sharing that area with the transfers, or left or right of files
  and transfers over their whole height.
- The terminal of a tab can move into its own window and stays with that tab and server. Docking
  or closing the window puts it back, closing the tab closes the window, and only closing the
  main window quits. After a disconnect the window stays and gets a new shell on reconnect.
- With the keyboard in it, everything goes to the shell except Ctrl Tab, Ctrl Ö (to the terminal
  and away), Ctrl Shift C and V and a shortcut set for its own window. In that window only
  Ctrl Ö and that shortcut lead out, back to the main window.

### Security

- Unknown host key: ask. Changed key: block, and nothing is sent before the check. FTPS
  certificates are verified; self signed ones use the same dialog and are pinned. FTPS never
  falls back to FTP. Only explicit FTPS (`AUTH TLS`); implicit FTPS is not spoken.
- Passwords and key passphrases live only in the Windows Credential Manager. Key files stay
  where they are, only the path is stored. Secrets use types that cannot be printed.
- Names from the server are untrusted: reject `..`, separators, drive and stream colons,
  reserved Windows names, trailing dots. Never write outside the chosen folder, do not follow
  links when deleting.
- Terminal: no clipboard access for the server, links open only on click, warning before
  pasting several lines.

## Data

Everything lives in `%APPDATA%\Sluice`: `settings.json`, `servers.json`, `known_hosts.json`,
`tabs.json` (which servers are in the tabs, nothing secret), `synced.json` (past transfers, for servers that do not keep file times), `edits/` (copies of the
files being edited), `themes/`, `logs/`.
`SLUICE_DATA_DIR` overrides the folder for tests.

## Milestones

| | Version | Result |
|---|---|---|
| 0 Foundation | 0.1.0 | Project files, design system, workspace, component showcase, four risk tests |
| 1 Connect and browse | 0.2.0 | Server list, logins, host key dialogs, FileZilla import, both columns |
| 2 Transfer | 0.3.0 | Queue, upload, download, comparison, folder actions, drag and drop |
| 2a Tabs | 0.3.1 | Several connections side by side |
| 2b Operation and settings | 0.3.2 | Resizable areas, typed paths, inline rename, settings |
| 3 Edit | 0.4.0 | Open in editor, upload on save, conflict question, recovery |
| 4 Terminal | 0.5.0 | Shell below the files, colours, resize, scrollback, copy and paste |
| 5 FTPS and FTP | 0.6.0 | Same features without terminal, certificate dialog, plain FTP warning |
| 6 Customise and search | 0.7.0 | Own themes, shortcut editor, Ctrl K |
| 6a Layout and look | 0.7.1 | Terminal placement and window, icon rail, more themes, color wheel |
| 7 Hardening | 1.0.0 (on Kiran's word) | Connection loss, large folders and files, UX and security review |

Each milestone ends with something that can be tried. Tests never touch real servers.

## Targets for 1.0 (release build, this PC)

Window visible in under 1 second, 10,000 files scroll without visible stutter, SFTP speed at
least on par with FileZilla against the same server.
