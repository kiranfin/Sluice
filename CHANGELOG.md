# Changelog

## 1.1.1

- Sluice opens where you closed it: with the same size, on the same screen, and maximized if it
  was. Before, every start showed a window of the same size in the middle.

## 1.1.0

Sluice updates itself and says who made it and what changed.

This version still has to be installed by hand. Updates come by themselves from the next one on.

- At the start Sluice asks GitHub for a newer release and shows its number and notes. "Update
  now" loads it, "Skip this version" keeps quiet about that one, "Later" asks again at the next
  start. Without internet nothing appears.
- An update is installed only if its signature fits the key inside Sluice and the installer is
  exactly the signed one. Then Sluice closes, Setup runs and Sluice comes back with its tabs.
  Running transfers, commands and unsaved files are asked about first.
- The portable program shows the same news and opens the release page instead.
- New page "Updates" in the settings: switch off the search at the start, or search now.
- The "Help" menu has "Check for updates" and "Changelog". The changelog shows every version
  and marks the one you have.
- "About Sluice" names who made it and links to the project on GitHub.

## 1.0.1

Nothing changes in the app. A test of the live log that could fail by chance now waits for
both outputs of `tail`.

## 1.0.0

English, the keyboard, the mouse and staying usable when something breaks.

Coming from 0.7.1? The built-in editor, the comparison of whole folders, earlier versions, jump
hosts, server commands, live logs, search and archives on the server and much more came with
0.8.0 to 0.14.1, listed in the
[changelog](https://github.com/kiranfin/Sluice/blob/v1.0.0/CHANGELOG.md).

- Sluice speaks German and English. It follows Windows, German there and English everywhere
  else, and "Language" under Settings, Appearance can fix either one. A change shows at once,
  without a restart. Sizes, numbers, dates and the names of keys follow.
- The search (Ctrl+K) finds a command by its German and its English name.
- The right click menu of text fields and of the editor is Sluice's own, in both languages,
  where the toolkit had one in English only.
- The installer is German or English, as Windows is.
- Everything works without the mouse. At the start the keyboard is on the server list, Tab goes
  through sidebar, this PC, server and lower area, a list is one stop, and Ctrl+1, Ctrl+2 and
  Ctrl+3 jump to an area.
- F1 (or "Shortcuts" under "Help") lists every key in groups, with a field that narrows the
  list.
- New keys: Ctrl+N new server, Ctrl+B fold the sidebar, F3 preview, F9 permissions, Ctrl+O choose
  a folder, Ctrl+P copy the path, Ctrl+Shift+H terminal here, Ctrl+Shift+L follow a log,
  Ctrl+Shift+D terminal in its own window, and Ctrl+Shift+T as a second key for the terminal,
  for keyboards without Ö. A key you gave to something else stays yours.
- Home, End, Page up and Page down move in the file lists, with Shift they select. The menu key
  and Shift+F10 open the context menu.
- A dialog starts in its first field or on the safe button, Tab stays inside it, and afterwards
  the keyboard is back where it was.
- A frame pulled over a list marks its rows, as in the Explorer: on the size, date or status, in
  the free space beside a name or below the last row. Ctrl flips the touched rows, Shift adds
  them, Escape brings the old selection back, and at the edge the list scrolls on. A file is
  dragged by its icon or name, a selected one anywhere.
- In the comparison, pulling down the ticks sets every line like the first one.
- A click below the last row lets go of the selection.
- The wheel moves lists, forms and the editor over a few frames instead of at once. "Reduce
  motion" under Settings, Appearance turns that off.
- Everything that scrolls has a thin bar that shows while it moves and under the pointer.
- Dropping on a folder or on a part of the path of the same side moves into it, and the chip at
  the pointer says whether something is moved or sent. Nothing is ever replaced: a name that is
  taken stays where it is and is named. "Undo" takes a move back for ten seconds, a live
  server asks first, and what is open in the editor follows.
- "Move …" in the right click menu does the same with a field for the folder.
- While something is dragged, a folder opens under the resting pointer, the list scrolls at its
  edges, and Escape ends the drag and shows the folder one came from.
- Back and forward: the side buttons of the mouse and Alt+Left or Alt+Right go through the
  folders a side has shown. Backspace still goes one folder up.
- Tabs of connections and of the editor are dragged into another order, or moved with
  Ctrl+Shift+Page up and Page down.
- A double click on the divider between two areas brings back its size, and Ctrl with the wheel
  changes the letters of the editor.
- A screen reader reads a file row as a whole (name, size, date, status, hidden, selected), and
  rows of the comparison, the transfers and the search the same way. The text of a question, the
  notes at the foot of the lists and the status bar are read too, and every button, field and
  list has a name. It still cannot announce anything by itself, which the UI toolkit cannot do.
- In all nine themes the edges of tick boxes, the scrollbar and focus rings are at least 3:1
  against what is behind them, and hidden files, which are only a little paler now, stay
  readable. The orange accent of the three light themes is a little darker. A server without a
  connection shows a ring instead of a grey dot.
- A grey button of the toolbar says in its tooltip what it is waiting for.
- The path bar leaves out folders where it has no room, instead of cutting every name, and
  "open in the editor" gives way before the name of the file does.
- Errors of Windows are said in words instead of as "(os error 5)", what a server reports is
  followed by what to do, and the two short errors of the transfer list say more.
- On the first start the empty server list says what to do.
- The search (Ctrl+K) also finds "Edit with an external program".
- Folders of this PC are written with backslashes everywhere, and "Close" in the German editor is
  as wide as its word.
- A broken connection no longer leaves a tab half dead. Lists are read again over a new
  connection, a refused login is not tried over and over, and the password for sudo is asked for
  again.
- What could not be uploaded on save because the connection was gone is remembered and sent once
  it is back. A file that is newer on the server still wins.
- A comparison says that nothing was sent and keeps its ticks, the server search keeps what it
  found and offers to search again, moving files says what was moved and offers no undo, and
  packing or unpacking says that nobody knows how it ended.
- Connecting, a folder that takes long and gathering what to copy can be cancelled.
- Folders with tens of thousands of entries stay usable. A click or an arrow key takes a few
  hundredths of a second in a folder of 50,000 instead of a fifth, and filtering, selecting all
  and copying a long list no longer hold up the window.
- Control characters in names, such as one that turns the writing around, are shown as a sign
  instead of taking effect. Names that differ only in case keep one order.
- A file that another program holds open is named as such, not as a missing permission. Saving
  in the editor on a full drive leaves the file as it was.
- All damaged data files are named, not only the first, and what goes wrong while starting is
  said in the chosen language.
- Names and messages of a server are shown harmlessly everywhere, not only in the file lists:
  also in questions, tabs, the path bar, the search, notes and the status bar.
- Packing as .zip, or on a server without GNU tar, refuses a name with a line break or another
  control character. Such a name was read as two, so that a file nobody had chosen could end up
  in the archive.

## 0.14.1

Fewer things in sight.

- The server form shows what a connection needs. "Verbinden über", the web address, further
  folder pairs, ignored names, upload on save, earlier versions and commands are folded under
  "Erweitert", whose heading says how many of them are in use. It opens by itself if one of them
  is wrong.
- On the server side of the right click menu, "Log ansehen", "Terminal hier öffnen", "Mit
  externem Programm bearbeiten", "Packen …", "scp-Befehl kopieren" and "Zugriffsrechte …" are in
  the submenu "Erweitert". The menus below the title bar, the search and the shortcuts are as
  before.
- In the settings, the limits of the earlier versions are folded under "Erweitert".

## 0.14.0

Editor and pictures.

- The editor keeps several files open as tabs, each with its own text, undo history, search and
  position. Tabs of equal names say the folder or the server, a tab shows unsaved changes,
  trouble and loading, and files of a live server have the red edge.
- Ctrl+Tab and Ctrl+Shift+Tab change the file, Ctrl+W closes it. Several selected files open
  together with F4 or Enter, at most ten at once.
- The editor can be put away with Escape or its button, also while a file is still being sent.
  The status bar says how many files are in it and how many are not saved, and names a file that
  did not arrive. Clicking there, Ctrl+E, the search (Ctrl+K) or opening a file brings it back.
- Closing all files asks once and lists those with changes. "Alle speichern und schließen"
  closes what has arrived on the server and keeps open what did not.
- Escape no longer closes a file. It closes the search first and then puts the editor away.
- Files of this PC open in the editor too, with a double click, Enter, F4 or "Bearbeiten".
  Ctrl+S writes into the file itself, so rights, links and attributes stay, in the encoding and
  with the line ends it had. "Mit externem Programm bearbeiten" opens the file without a copy.
- What another program changes is noticed. Without unsaved text the file is read again, with
  unsaved text a bar offers to compare or reload, and saving asks: keep both, overwrite or
  cancel. A removed file is made again by saving.
- A read-only file or one that another program holds keeps its content, and the footer says why.
  Unsaved text is offered again after a crash.
- "Speichern und hochladen" sends a file of a linked folder to its connected server, asking
  first if the file there is newer.
- Pictures (PNG, JPEG, GIF, WebP, SVG and ICO) are shown in a preview, with a double click,
  Enter or "Vorschau", on this PC and on the server. The arrow keys page through the pictures of
  the list as it is sorted and filtered, and the selection follows.
- The preview fits the picture or shows it at 100 %, zooms with plus and minus or Ctrl and the
  wheel, is moved by dragging and shows transparency on a checkerboard. SVG opens as text with
  F4 or "Als Text bearbeiten", a server picture can be downloaded from there.
- Limits keep a picture from taking the computer down: 50 MB per file (SVG 2 MB), checked before
  the download, 50 million pixels, checked before decoding, and 8192 pixels per side on screen.
  A cut off JPEG is said to be incomplete.
- SVG is drawn in a second process of Sluice that is ended after ten seconds, and opens no file
  or address it names.

## 0.13.0

Work on the server.

- "Log ansehen" follows a file on an SFTP server, from its context menu or the search (Ctrl+K).
  A tab "Log" below the files shows the last 500 lines and everything that is added.
- Errors and warnings stand out, with the lines that belong to them, such as a stack trace.
- The lines can be filtered by words and by "Warnungen und Fehler" or "Nur Fehler", held still
  with "Anhalten", which counts what arrives meanwhile, and copied.
- A file that is missing, moved away, replaced or not readable is said so. A missing one is
  followed as soon as it appears. After a lost connection "Wieder verfolgen" starts again.
- Up to three logs per server, 10,000 lines each, kept in memory only. A log only reads, so live
  servers ask nothing, and closing the tab ends its logs.
- Files of root can be edited with `sudo` on SFTP servers. A file that may not be read offers
  "Mit sudo öffnen" (for another program this is a question), a refused save "Mit sudo
  speichern", and the question about writing directly offers it as a second way. A log of a
  file that may not be read offers "Mit sudo verfolgen".
- Saving with `sudo` keeps what any upload keeps: owner, rights and links stay, a file that
  changed on the server is a conflict, the old content is kept as an earlier version on this PC
  and the new one takes its place in one step. A sudoers file is checked first.
- The password of `sudo` is asked once per connection, kept in memory only and forgotten on
  disconnecting. A wrong one is never tried again by itself. The editor says "Mit sudo" and the
  status bar that the password is known. An account that may not use `sudo` is told so, and
  where `sudo` wants a terminal, Sluice leads there.
- A file that is closed in a closed folder is no longer offered to be written directly, which
  could only fail.
- "Auf dem Server suchen" (Ctrl+Shift+F, also in Ctrl+K and the menu) looks through the server
  folder on screen, or the one selected folder, and everything below it, by name or in the
  contents of files. In a name `*` stands for any text, everything else is taken as typed.
- Hits arrive while the server is still looking, and the search can be cancelled. It stops at
  1000 hits, takes 50 per file, leaves out files over 20 MB and says how many folders it could
  not read. The ignored names of the server are left out unless a switch takes them in.
- A found name leads to its folder, a found line opens the file there. The result is still there
  when the search is opened again.
- Over FTP and FTPS, and where a login runs no commands, names can be searched.
- "Entpacken …" unpacks a `.zip`, `.tar.gz` or `.tgz` on an SFTP server without downloading
  it. Sluice first says what is in it and then unpacks into a new folder beside it, "shop", else
  "shop (2)", so nothing is ever replaced. Too little room on the server is warned about.
- An archive is refused if it leads out of its folder (by a path or a link), writes below
  something that is no folder, has control characters in a name or is encrypted. Special rights
  of files are dropped.
- "Packen …" makes a `.tar.gz` or `.zip` of what is selected, everything as it is or without the
  ignored names of the server. A name that exists is refused. Where `zip` is missing,
  `.tar.gz` is offered.
- A strip above the lists shows how far it is and stops it, one job per server. Stopping, an
  error and a lost connection remove what was started. Closing the tab and quitting ask first.

## 0.12.0

Automation. Everything here is off until you turn it on.

- A server can be marked as "Live-Server" in the server form. Its tab and its entry in the lists
  get a red edge, the status bar says "Live", and tooltips and screen readers say it too. A copy
  of such a server is marked as well.
- On a live server, "Alle hochladen" and uploads from the comparison ask first and name the
  files. Where newer files on the server would be replaced, the same question says so.
- The question before deleting on such a server names it and carries the mark. Single uploads and
  saving in the editor do not ask.
- Server commands: an SFTP server can have saved commands, each with a name, one line and a
  folder of its own if wanted. They start from the menu "Server" or from the search (Ctrl+K)
  while connected, and run in the login shell. A command whose folder cannot be entered does
  not run.
- A new tab "Ausgabe" below the files shows what a command writes, how long it runs and how it
  ended, with "Stoppen", "Noch einmal" and "Kopieren". The last ten runs of a server can be
  looked at again. The output is kept in memory only.
- A live server asks before every command and shows the line and the folder.
- Disconnecting, closing a tab or quitting while a command runs asks first. Windows tells you
  when a long command has ended while Sluice was not in front.
- "Nach dem Hochladen": one of the commands can follow uploads. It runs once when all uploads to
  that server have arrived, and once more if others arrived while it ran. Downloads and saving in
  the editor do not start it.
- If a file failed, was stopped or waits for an answer, it does not run; the status bar says how
  many are missing and offers "Trotzdem ausführen". On a live server it never runs by itself, the
  status bar offers it as a button.
- The status bar says whether it runs, is done or has failed. Only a failure opens the output.
- "Beim Speichern hochladen": while a server is connected, a file saved in a linked folder goes up
  by itself, whichever program saved it. Live servers cannot have it, and a copy of a server
  starts with it off. Files changed while nothing was connected are not sent.
- Names under "Nicht hochladen" stay here. A renamed file goes up under its new name, and nothing
  is ever renamed or deleted on the server because of what happened on this PC.
- A file that is newer on the server, or a new name the server already has, is not replaced. The
  status bar says so and leads to the differences or to the comparison. More than 50 changed files
  at once are not sent either.
- The status bar says "Beim Speichern: an" and a click pauses it. Such uploads do not open the
  transfer list unless one fails, and earlier versions are kept as usual.

## 0.11.0

Login.

- Servers that ask for a one-time code work. Their questions appear in a dialog, after the
  password or after a key, and what you type is not saved. A saved password is filled in only
  where a server plainly asks for it.
- After such a login, files, transfers and the terminal share that one connection, so the code is
  asked only once. Where the server allows only a few sessions on it, transfers wait for each
  other.
- A wrong code or password offers "Noch einmal", or another password. A server that stops
  waiting for the answer is reported.
- Where such a connection is lost, the transfers wait instead of failing. The list and the status
  bar say "Wartet auf Anmeldung" with "Anmelden", and after the new login they go on where they
  were. No dialog opens by itself, and Windows tells you when only waiting ones are left.
- If the server's address, user or key was changed in the meantime, the waiting transfers fail
  and say so.
- "SSH-Agent" is a fourth way to log in over SFTP. The keys of the Windows OpenSSH agent and of
  Pageant, which KeePassXC and 1Password also speak, form one list. Sluice saves no key and no
  password for it.
- "Automatisch" tries up to five of those keys, or one is chosen in the server form. A chosen key
  that the agent does not have at the moment stays shown as missing.
- Files, transfers and the terminal share one connection, so a hardware key wants one touch. When
  that connection is lost, it is opened again by itself.
- Where the login with the agent fails, the message says why: no agent runs, it has no key, the chosen
  one is missing, the request was declined or the server took none.
- "Verbinden über" in the server form reaches an SFTP server through another saved one, also
  through several in a row. Files, transfers and the terminal all go that way.
- Every server on the way is checked and logged in to on its own, with its own key, password or
  code. The dialogs name it, and the status bar says "Verbunden mit … über …".
- Removing a jump host asks first and names the servers that use it. They do not connect until
  another way is chosen, and are never connected to directly instead.
- A jump host that allows no forwarding and one that cannot reach the server are told apart.
- "scp-Befehl kopieren" adds `-J` for such a server.
- "Server übernehmen …" replaces the import from FileZilla and also offers the servers of
  `~/.ssh/config`, with their key files and jump hosts. Ticking a server ticks its jump host.
- Entries that need `ProxyCommand` or depend on a `Match` block are named with the reason. Both
  sources are only read, and one that cannot be read does not hide the other.

## 0.10.0

Daily helpers.

- Strg+F, "Liste filtern" in the menus, opens a field above the list of the active side. Every
  typed word has to be in the name, what was found is marked, and the list says "12 von 340".
  Escape closes the filter first and deselects only the next time.
- "Alle hochladen" and the search (Strg+K) still see the whole folder. Selecting, copying and
  deleting only touch what is shown.
- Typing in a list goes to the first name that starts so. The same letter again goes to the next
  one.
- "Pfad kopieren" copies the full paths of the selection, on either side.
- "scp-Befehl kopieren" writes the command for PowerShell that fetches a file or folder from an
  SFTP server, with port and key file. Names that cannot be written safely get no command.
- A renamed file or folder stays selected.
- Every running transfer shows its speed. The status bar shows the speed of all of them and,
  after a few seconds, roughly how long the rest takes. It counts "Übertragungen" instead of
  files.
- When a queue that ran 10 seconds or more ends, or only waits for an answer, while Sluice is
  not in front, Windows shows a message. It counts the files and names the server, and a click
  brings Sluice back. Settings, Layout switches it off.
- Downloads over slow connections move their progress twice a second.
- "Zugriffsrechte …" changes the rights of what is picked on the server, by ticks or as a number.
  Where the picked entries differ, only what you tick changes.
- The content of folders changes only after an extra tick, with their own rights for folders and
  files. Links are left out, and what could not be changed is listed.
- Pure-FTPd with `-b` shows links to files as ordinary files. There the rights of the file they
  point to change with them.
- "Terminal hier öffnen" starts the SSH terminal in the selected server folder, or in the one on
  screen. A terminal that already runs only gets the `cd` line, which Enter sends.
- A server can link more than one folder pair. "Ordner verknüpfen" adds a further one, and
  comparing and uploading work in each.
- The star in the path bar marks folders and leads back to them, and opens both sides of a pair.
  Bookmarks are also found with Strg+K.
- The server form lists further pairs and bookmarks. Saving it keeps what was linked or marked
  meanwhile.
- "Webadresse kopieren" copies the address of a file or folder, for pairs that have a web
  address (`http` or `https`).
- Servers can be grouped. The form takes a group and offers the known ones. The sidebar, the
  server dialog and the menu "Server" list each group below its name.
- A heading folds its group away, and it stays folded. A connected server stays in sight. The
  narrow rail shows every server, with a line between groups.
- "Duplizieren", in the menu of a server and in the server dialog, puts a copy into the form.
  Saving it takes the password along if server, user and protocol are still the same.

## 0.9.0

Comparing whole folders, seeing what differs and keeping what an upload replaces.

- Uploading a folder leaves out the files the server already has and says how many. A file picked
  directly is always sent.
- "Abgleichen" (F6) compares the whole linked folders, subfolders included. It stands in the
  toolbar, in the menu "Übertragung" and in Strg+K, and the status bar offers it where only the
  files on screen were checked.
- The result is one list with a filter by state. New and changed files are ticked, newer and
  server only files are not. A new folder without files is listed, too.
- "Hochladen" sends the ticked files and never replaces a file that has changed on the server
  since the comparison. A newer server file is only overwritten after a question.
- Files that are being uploaded show "Wird übertragen" and cannot be ticked. They leave the
  list once they have arrived.
- "Vom Server löschen" removes ticked files and folders that only the server has, after a
  question that names them and says how many files a folder holds.
- To make room in the toolbar, "Neuer Ordner" and "Aktualisieren" show their names from 1600
  pixels of width and "Übertragungen" from 1720.
- "Unterschiede zeigen" shows both versions of a text file, side by side or below each other,
  with the server on the left and this PC on the right. It stands in the menu of a file marked
  as differing, at the end of a row of the comparison (also Enter or a double click) and in the
  question about a server file that changed while it was edited.
- F3 and Shift+F3 jump between the changes, "Ganze Datei" shows the unchanged lines too. Files
  over 1 MB, files that are no text and files that only differ in encoding or line ends get a
  note instead.
- Before an upload replaces a file on the server, the old content is kept on this PC. "Frühere
  Versionen" in the menu of a server file lists these versions, shows what differs and restores
  one. Restoring is a normal upload, so what it replaces becomes a version too.
- Kept are 10 versions per file, files up to 20 MB and 1 GB in all, the oldest go first. A larger
  file, or one the server does not let be read, is uploaded without a version and the queue says
  so. If this PC cannot store the version, the upload stops.
- The new settings page "Versionen" switches this off or changes the limits, shows how much is
  used and deletes everything. A single server can be left out in its settings. Files deleted on
  the server are not kept.

## 0.8.0

A built-in editor for server files.

- The base of it: syntax colors for about two hundred file types, taken from the colors of the
  chosen scheme. Typing stays smooth with colors at 1 MB and without them at 10 MB.
- The rules for reading a file: its type, its character set (UTF-8, UTF-16 and Windows-1252)
  and its line ends. What is not changed is written back byte for byte.
- "Bearbeiten" now opens a server file inside Sluice, and Strg+S uploads it. Another program
  can still be chosen on the settings page "Editor". `.svg` files can be edited now.
- Nothing typed gets lost: closing asks about unsaved changes, and two seconds after the last
  key the text is kept on this PC. After a crash it is offered again and is never uploaded
  without Strg+S.
- A failed upload stays in the editor with "Erneut versuchen", and a save during an upload is
  sent after it. Characters that Windows-1252 lacks can be saved as UTF-8.
- Search and replace (Strg+F and Strg+H), where "Alle ersetzen" is one step to undo, and going
  to a line (Strg+G). Undo, redo and line breaks have buttons above the text, and the file type
  can be changed below it.
- The settings page "Editor" has the font size and the line breaks, and the menu of a server
  file has "Mit externem Programm bearbeiten".
- In the light schemes, marked text and search hits could hardly be seen, in every field.
  They now take the accent color, and code lies on a lighter surface there.

## 0.7.2

Fixes from the security and bug review.

- Replacing a file on the server no longer makes it readable for more people, not even while it
  is being copied. The temporary file gets the rights and, over SFTP, the owner of the old one
  before any content is sent. Where the server does not allow that, Sluice asks whether to write
  into the file itself.
- A lost connection while a file is put in place no longer leaves the server without it, and an
  upload that had already arrived is not reported as a conflict. If the server stays away, the
  message names the file the old content is in (it ends in `.old`).
- A download that fails leaves no temporary file on this PC, also when the server is gone.
- Deleting a folder over FTP no longer follows links on servers that show them as ordinary
  folders (Pure-FTPd with `-b`, for one). Sluice asks the server where a folder really is and
  removes such a link itself. Downloading a folder leaves it out instead of going round in
  circles.
- An FTPS server that had a certificate Windows trusts and now shows one it does not is stopped
  like a changed key, instead of being offered as a new server.
- A server with several host keys is asked for the kind Sluice already knows, so a further key
  no longer looks like a changed one.
- A wrong password counts as one failed attempt, not two, where the server takes passwords.
- Changing the host or user of a server, or switching it to plain FTP, forgets the saved
  password unless a new one is typed.
- Several instances of Sluice no longer overwrite each other's servers, trusted keys, settings
  and transfer records. Each change is made to what is on disk at that moment, and a window that
  comes to the front reads what the others saved. The open tabs stay the exception: the instance
  that saves last wins.
- Data files are written to the disk before they replace the old ones, so a power cut does not
  leave an empty one.
- A log over 5 MB is kept as `sluice.old.log` at the next start and a new one begins.
- Quitting asks first while files are copied, something on a server is being changed or a saved
  edit has not arrived yet. On yes, running transfers are cancelled and get up to five seconds
  to remove what they left.
- A file that is uploaded again while an older version of it is still being copied is copied
  once more afterwards, instead of being skipped.
- `CONIN$`, `CONOUT$` and `COM` or `LPT` with a raised 1, 2 or 3 are refused as file names.
- Linked folders are recognised also when the path on this PC is written in different case.
- Releases come with `SHA256SUMS.txt`. They are built by a job that cannot write to the
  repository, with pinned actions and a fixed version of Inno Setup.
- Two instances of Sluice can no longer give a temporary file or a server the same name. This
  also made single UI tests fail now and then, because two of them shared a folder.

## 0.7.1

Layout, terminal placement and look.

- The two file lists move on their own. Going into a folder on one side no longer moves the other
  side along, which also opened folders there that do not exist. "Neu" and "Geändert" show while
  both sides are at the same place below the linked folders.
- The back button of the mouse goes one folder up in the list under the pointer, as in FileZilla.
- Sluice has an app icon, two offset arrows on blue, which Windows shows in the taskbar, Alt+Tab,
  Explorer and Task Manager. The logo in the title bar has the same shape in the main color of the
  theme. It also shows under "Über Sluice" and before the first server is saved.
- "Über Sluice" names FTPS and FTP too, not only SFTP.
- The terminal can be below the file lists, left or right of them. Change it with the buttons in
  its heading, its right click menu or under "Einstellungen", "Layout". At the side it takes the
  whole height, so the transfers stay visible next to it.
- The terminal of a tab can move into a window of its own ("Terminal in eigenem Fenster"), also
  onto a second screen. "Andocken" or closing that window brings it back, and the shell runs on
  the whole time. Several tabs can each have their window. Its place on screen is not remembered.
- The server list can be folded into a narrow column of icons, with the button above it or a
  shortcut of your own ("Serverliste einklappen").
- Six more color schemes: Mitternacht, Wald, Espresso, Schwarz, Sand and Nebel.
- Any accent color from a color wheel ("Akzentfarbe", "Eigene Farbe"), with a brightness slider
  and a field for the color code. Where it would be hard to read on the background, focus rings,
  progress bars and icons use a lighter or darker step of it.
- Larger select fields, text fields and settings window.
- The two file lists keep their proportion when the window changes size. Before, the left one
  kept its width in pixels. The split starts equal again once after this update.
- In a narrow list the date and size columns give way first, so that "Status" stays readable.
- The page "Bausteine" is gone.
- Icon and color of each server can be chosen under "Server verwalten": 59 icons and seven colors
  of the theme. The icons take one row; the arrow behind it folds out all of them. A new server
  still gets a color by itself until you pick one.
- Every push to `main` publishes a release with an installer and a portable program.
- Development: GitHub runs format, lint, all tests and the dependency checks on every push.

## 0.7.0

Search and customising (milestone 6).

- A search, opened with Strg+K, the field in the toolbar or "Bearbeiten". It finds the files of
  the two folders on screen, the saved servers and the commands. Arrow keys choose, Enter does it.
- Shortcuts can be changed in the settings under "Tastenkürzel": click on the keys and press
  others. A key that was in use moves over, and Sluice says from whom. "Alle zurücksetzen" brings
  back the built-in keys. Strg+A, Esc and copy and paste stay as they are.
- "Neuer Server" and "Aus FileZilla übernehmen" can be given keys too.
- Color schemes of your own: one JSON file each in `themes` below the data folder. A file starts
  from a built-in scheme and only has to name the colors that differ. "Neu aus diesem" in the
  settings writes a copy of the current scheme and opens it in the editor, "Neu laden" reads the
  files again. A file that cannot be used is named in the window.
- To make room for the search, "Übertragungen" shows its name only from a window width of
  1600 px, and the tools for changing files only from 1440 px.
- Development: a test build needs about 3 GB instead of 16 GB in `target`. Dependencies are built
  without debug info, own code with line numbers only, and the integration tests are one program
  per crate.

## 0.6.0

FTPS and FTP (milestone 5).

- Sluice connects to FTPS and FTP servers. Comparison, transfers, renaming, deleting and editing
  work as with SFTP. There is no terminal for them.
- The server form has a field "Protokoll". Plain FTP is marked as unencrypted there and in the
  status bar. FTPS and FTP log in with a password, stored or asked every time.
- FTPS encrypts before anything is sent (explicit TLS 1.2) and never falls back to FTP.
  Certificates that Windows trusts connect directly. Any other one is shown with its fingerprint,
  remembered once accepted, and blocks the connection if it changes.
- An interrupted upload continues where the server allows it and starts over where it does not.
- On servers without `MLSD` (such as vsftpd) file times are asked one by one, so large folders
  list more slowly there.
- The import from FileZilla no longer takes over implicit FTPS (port 990), which Sluice does not
  speak.

## 0.5.0

Terminal (milestone 4). SFTP only.

- A shell on the server below the files, opened with the "Terminal" button or Strg+Ö. The lower
  area now has the two pages "Übertragungen" and "Terminal".
- Every tab has its own shell. It starts when the terminal is first opened, keeps running while
  another tab is in front and ends with its tab or connection. It starts in the home folder of
  the account, not in the folder on screen.
- While the terminal has the keyboard, keys such as Strg+W, Strg+K and the F keys go to the
  shell. Strg+Tab, Strg+Ö, Strg+Umschalt+C and Strg+Umschalt+V stay with Sluice.
- Colors in all three themes, 10000 lines to scroll back (wheel or Umschalt+Bild auf and ab),
  selecting with the mouse, copy and paste, also from the menu of the right mouse button.
- Safety: the server cannot read or change the clipboard, an address only opens with Strg+click,
  and pasting more than one line asks first.
- A shell that has ended can be started again with Enter.
- Closing a tab ends its shell without asking, also while a command is running in it.
- The shell needs a UTF-8 locale on the server for umlauts to be typed correctly, as with other
  SSH clients.

## 0.4.0

Editing server files (milestone 3).

- "Bearbeiten" (F4, double click or Enter on a server file) downloads it and opens it in the
  editor. Every save is uploaded. The row says "im Editor offen" and the status bar shows where
  the file stands.
- If the file on the server changed in the meantime, Sluice asks: overwrite, keep both or cancel.
- If an upload fails, the copy stays on this PC. Changes left behind by a crash or by quitting
  are offered at the next start.
- Closing or disconnecting the last tab of a server asks first while files of it are open.
- Nothing from a server is ever run: without a chosen editor, only plain text files go to the
  program Windows knows for them, everything else opens in the Windows editor.
- Settings have a page "Editor" for a program of your own.

## 0.3.2

Operation and settings.

- The divider between the two lists, the one above the transfers and the column widths can be
  dragged. A narrow list keeps room for the names.
- A folder can be typed: a click on the free room of the path bar or Strg+L, then Enter. If it
  does not exist, the list stays and a message says so.
- Renaming happens in the row (F2) with the name without its ending selected, and a new folder
  appears as a row. Both are only carried out with Enter; Escape or a click elsewhere discards.
- The lists can be sorted by status.
- Settings (Strg+,): color scheme, accent color, typeface, row height, both lists or only the
  server, server list, lower area, hidden files and an overview of the keys. Everything is kept
  for the next start.
- Menus as in the mockup, with "Hilfe" for the keys and "Über Sluice".
- New keys: Strg+S servers, Strg+U upload, Strg+D download, Strg+Umschalt+U upload all,
  Strg+Umschalt+N new folder, Strg+H hidden files. Tooltips name them.

## 0.3.1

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

## 0.3.0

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
