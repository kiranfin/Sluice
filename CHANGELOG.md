# Changelog

## 0.3.1 (in development)

Tabs.

- Several connections side by side, one per tab in the title line. Each tab keeps its own
  folders and selection; the transfers of all tabs run in one queue, which names the server.
- A click on a server goes to its tab, uses an empty one or opens a new one. The right mouse
  button offers "In neuem Tab verbinden" on a server and "Tab duplizieren", "Verbindung
  trennen" and "Tab schließen" on a tab.
- Strg+T, Strg+W and Strg+Tab open, close and switch tabs. The middle mouse button closes too.
- Closing asks first if something on the server is being changed, or if it is the last tab of a
  server with running transfers.
- The tabs of the last time open again at start, without connecting.
- A question for a password in a tab in the back waits there and does not take the keyboard.
- Fixed: uploading a file to the same path on a second server counted as already under way.

## 0.3.0 (in development)

Transfer (milestone 2). SFTP only.

- Upload and download files and folders, by button or by dragging between the columns. Files can
  also be dragged in from the Explorer.
- A queue with three transfers at once, progress, cancel and retry. A lost connection is retried
  and continued where it stopped.
- Uploads go to a temporary file first and replace the target only when complete. Where a folder
  does not allow that, Sluice asks before writing into the file itself.
- The linked folders are compared and marked "Neu", "Geändert" or "Server neuer". "Alle
  hochladen" sends what is new or changed and never replaces a newer server file.
- Each server has a list of names that are not uploaded: `.git`, `node_modules` and `.env*`
  unless changed.
- Delete (on this PC into the recycle bin), rename and new folder on both sides. A newer file is
  only overwritten after a question.
- Dragging from Sluice into the Explorer is not possible yet.
- A denser desktop look: menus in the title bar, a toolbar and compact file rows.
- Servers are managed in a dialog. Changes are saved with "Speichern" or "Verbinden", and
  switching or closing with unsaved changes asks first. Without any server it opens by itself.
- Without a connection this PC stays on the left, and the right side offers the servers.
- Unknown and changed server keys are asked about in a dialog. For a changed key, staying
  disconnected is the main button.

## 0.2.0

Connect and browse (milestone 1).

- Server list with add, change and remove.
- Login with password, key file (OpenSSH and PuTTY) or a question every time. Passwords are kept
  in the Windows Credential Manager.
- A new server key has to be confirmed. A changed one blocks the connection before anything is
  sent.
- Import from FileZilla. Its file is only read.
- Local and server folder side by side, with sorting and hidden files.
- FTP and FTPS servers are listed, but connecting to them comes later.
- The component showcase is now the "Bausteine" page. The sample file view is gone.

## 0.1.0

Project setup (milestone 0).

- Product brief, agent rules and design system.
- Cargo workspace with three crates, strict lints, unit, UI and server tests.
- App window with own title bar, three themes, accents, row heights and fonts.
- Component showcase with a file view that looks like the mockup, filled with sample data.
- Risk tests for the UI toolkit, SFTP, terminal rendering and FTPS session reuse.
