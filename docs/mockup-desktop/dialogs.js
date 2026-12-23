// Dialogs. Each is { title, width, body(), buttons, act }.
let DLG = null;
function show(d) {
  closeMenu();
  DLG = d;
  const { title, width = 430, body, buttons } = d;
  $('modal').innerHTML = `<div class="veil"><section class="dlg" role="dialog" aria-modal="true" aria-label="${esc(title)}" style="--dw:${width}px">
    <header>${esc(title)}<button data-close aria-label="Schließen"><svg viewBox="0 0 10 10"><path d="M.5.5l9 9M9.500.5l-9 9"/></svg></button></header>
    ${body()}<footer>${buttons.map(([t, , cls = '', off], i) => `<button class="btn ${cls}" data-act="${i}" ${off?.() ? 'disabled' : ''}>${esc(t)}</button>`).join('')}</footer></section></div>`;
  (d.focus && $(d.focus) || $('modal').querySelector('.btn.pri') || $('modal').querySelector('footer .btn:last-child')).focus();
}
const hide = () => { DLG = null; $('modal').innerHTML = ''; };
const message = (kind, head, html) => `<div class="in"><div class="msg">${kind ? icon(kind, kind === 'warn' ? 's-chg' : 's-new') : ''}<div>${head ? `<h2>${esc(head)}</h2>` : ''}${html}</div></div></div>`;
const note = (head, text) => show({ title: head, body: () => message('', '', `<p>${esc(text)}</p>`), buttons: [['OK', hide, 'pri']] });
const confirmBox = (head, text, ok, run, look = 'pri') => show({ title: head, body: () => message('', '', `<p>${esc(text)}</p>`), buttons: [[ok, () => { hide(); run(); }, look], ['Abbrechen', hide]] });

function askKey(s) {
  const done = () => { hide(); s.key = 'known'; S.live = true; draw(); };
  const fp = (label, v) => `<div class="mu">${label}</div><div class="fp mono">${v}</div>`;
  if (s.key === 'new') {
    show({ title: 'Unbekannter Server', width: 500, buttons: [['Stimmt, verbinden', done, 'pri'], ['Abbrechen', hide]], body: () => message('ask', `Ist das wirklich ${s.n}?`, `<p>Du verbindest dich zum ersten Mal. Vergleiche den Fingerabdruck mit dem, den dein Anbieter angibt. Stimmt er überein, merkt Sluice ihn sich und fragt nicht wieder.</p>${fp('Fingerabdruck (ED25519)', PRINT[0])}`) });
    return;
  }
  let ok = false;
  const box = { title: 'Verbindung gestoppt', width: 520, buttons: [['Neuen Schlüssel übernehmen', done, '', () => !ok], ['Getrennt bleiben', hide, 'pri']],
    check: (v) => { ok = v; $('modal').querySelector('[data-act="0"]').disabled = !v; },
    body: () => message('warn', `${s.n} meldet sich mit einem anderen Schlüssel`, `<p>Sluice hat die Verbindung gestoppt und kein Passwort gesendet. Entweder wurde der Server neu eingerichtet, oder jemand gibt sich als dein Server aus.</p>${fp('Bekannt seit 14. November', PRINT[1])}${fp('Jetzt gemeldet', PRINT[2])}<label class="chk"><input type="checkbox" id="checked">Ich habe den neuen Fingerabdruck am Server geprüft</label>`) };
  show(box);
}

const select = (id, value, options, extra = '') => `<select class="inp" id="${id}" ${extra}>${options.map(([v, t]) => `<option value="${v}" ${v === value ? 'selected' : ''}>${t}</option>`).join('')}</select>`;
const input = (id, value, extra = '') => `<input class="inp" id="${id}" value="${esc(value ?? '')}" ${extra}>`;

function manager(name = S.cur || SERVERS[0].n, err = '') {
  const s = SERVERS.find((x) => x.n === name) || SERVERS[0], f = (k) => `data-field="${k}"`;
  const label = (id, t) => `<label for="${id}">${t}</label>`;
  const login = s.proto === 'SFTP' ? [['pw', 'Passwort'], ['key', 'Schlüsseldatei'], ['ask', 'Jedes Mal nach dem Passwort fragen']] : [['pw', 'Passwort'], ['ask', 'Jedes Mal nach dem Passwort fragen']];
  const secret = { pw: label('m-pw', 'Passwort') + `<input class="inp" id="m-pw" type="password" placeholder="Unverändert"><span class="wide hint">Wird in der Windows-Anmeldeinformationsverwaltung gespeichert.</span>`, key: label('m-key', 'Schlüsseldatei') + `<div class="pair">${input('m-key', 'C:\\Users\\du\\.ssh\\id_ed25519')}<button class="btn">Durchsuchen…</button></div>`, ask: '' }[s.login];
  const body = () => `<div class="cols"><div class="col"><div class="lbox">${SERVERS.map((x) => `<button class="srow ${x === s ? 'now' : ''}" data-manage="${esc(x.n)}">${icon('server')}<span class="cut">${esc(x.n)}</span></button>`).join('')}</div>
      <div class="btns"><button class="btn" data-cmd="newServer">Neu</button><button class="btn" data-remove="${esc(s.n)}" ${SERVERS.length < 2 ? 'disabled' : ''}>Entfernen</button></div><div class="btns"><button class="btn" data-cmd="import">Aus FileZilla übernehmen…</button></div></div>
    <div class="form">${label('m-n', 'Name')}${input('m-n', s.n, f('n'))}
      ${label('m-proto', 'Protokoll')}${select('m-proto', s.proto, [['SFTP', 'SFTP (über SSH)'], ['FTPS', 'FTPS (verschlüsselt)'], ['FTP', 'FTP (unverschlüsselt)']], f('proto'))}
      ${s.proto === 'FTP' ? '<span class="wide bad">FTP überträgt Passwort und Dateien unverschlüsselt. Nimm es nur im eigenen Netz.</span>' : ''}
      ${label('m-host', 'Adresse')}<div class="pair">${input('m-host', s.host, f('host') + ' placeholder="server.example.net"')}<label for="m-port">Port</label>${input('m-port', s.port, f('port') + ' style="width:64px;flex:none"')}</div>
      ${err ? `<span class="wide bad" role="alert">${err}</span>` : ''}
      ${label('m-user', 'Benutzer')}${input('m-user', s.user, f('user'))}
      ${label('m-login', 'Anmeldung')}${select('m-login', s.login, login, f('login'))}${secret}
      ${label('m-local', 'Ordner auf diesem PC')}<div class="pair">${input('m-local', s.local, f('local'))}<button class="btn">Durchsuchen…</button></div>
      ${label('m-remote', 'Ordner auf dem Server')}${input('m-remote', s.remote, f('remote') + ' placeholder="Sonst der Startordner"')}
      ${label('m-skip', 'Nicht hochladen')}${input('m-skip', s.skip, f('skip'))}<span class="wide hint">Namen mit Komma getrennt, * steht für beliebigen Text.</span></div></div>`;
  const go = () => (s.host.trim() ? connect(s.n) : (manager(s.n, 'Gib die Adresse deines Servers ein.'), $('m-host').focus()));
  show({ title: 'Server verwalten', width: 740, body, server: s, buttons: [['Verbinden', go, 'pri'], ['Schließen', () => { hide(); draw(); }]] });
}
function changeServer(field, value) {
  const s = DLG.server;
  if (field === 'n') {
    if (!value.trim() || SERVERS.some((x) => x !== s && x.n === value)) return;
    TABS.filter((t) => t.cur === s.n).forEach((t) => { t.cur = value; });
  }
  s[field] = value;
  if (field === 'proto') Object.assign(s, { port: value === 'SFTP' ? 22 : 21, login: s.login === 'key' ? 'pw' : s.login });
  manager(s.n);
}

let take = FOUND.map((s) => s.n);
function importBox() {
  const left = FOUND.filter((f) => !SERVERS.includes(f));
  const run = () => { SERVERS.push(...left.filter((f) => take.includes(f.n))); manager(SERVERS.at(-1).n); draw(); };
  if (!left.length) return note('Keine weiteren Server gefunden', 'Alle Server aus FileZilla sind schon in Sluice.');
  show({ title: 'Aus FileZilla übernehmen', width: 460, buttons: [['Übernehmen', run, 'pri', () => !take.length], ['Abbrechen', () => manager()]],
    check: (v, id) => { take = v ? [...take, id] : take.filter((x) => x !== id); $('modal').querySelector('[data-act="0"]').disabled = !take.length; },
    body: () => `<div class="in"><p>Wähle aus, welche Server Sluice übernimmt. FileZilla bleibt unverändert.</p><div class="lbox" style="padding:4px 10px">${left.map((s) => `<label class="chk"><input type="checkbox" id="${s.n}" ${take.includes(s.n) ? 'checked' : ''}><span style="width:90px">${s.n}</span><span class="mu cut grow">${s.user}@${s.host}</span><span class="mu">${s.proto}</span></label>`).join('')}</div></div>` });
}

const PAGES = { look: 'Aussehen', layout: 'Layout', keys: 'Tastenkürzel' };
function settings(page = 'look') {
  const row = (k, t, opts) => `<label for="set-${k}">${t}</label>${select('set-' + k, S[k], opts, `data-set="${k}"`)}`;
  const box = (k, t) => `<label class="chk wide"><input type="checkbox" id="set-${k}" data-set="${k}" ${S[k] ? 'checked' : ''}>${t}</label>`;
  const forms = {
    look: () => row('theme', 'Farbschema', THEMES) + row('accent', 'Akzentfarbe', [['theme', 'Wie das Farbschema'], ['blue', 'Blau'], ['peach', 'Pfirsich']]) + row('font', 'Schrift', [['geist', 'Geist'], ['segoe', 'Segoe UI'], ['figtree', 'Figtree']]) + row('row', 'Zeilenhöhe', ROWS),
    layout: () => row('panes', 'Dateilisten', [['two', 'PC und Server'], ['one', 'Nur Server']]) + box('sidebar', 'Serverliste anzeigen') + box('dock', 'Unteren Bereich anzeigen') + box('hidden', 'Versteckte Dateien anzeigen'),
    keys: () => `<div class="keys">${Object.values(CMD).filter((c) => c.key).map((c) => `<span>${typeof c.label === 'function' ? c.label() : c.label}</span><span class="mu">${c.key}</span>`).join('')}</div>`,
  };
  show({ title: 'Einstellungen', width: 620, buttons: [['Schließen', hide]],
    body: () => `<div class="cols" style="grid-template-columns:150px minmax(0,1fr);height:320px"><div class="lbox">${Object.entries(PAGES).map(([k, t]) => `<button class="srow ${k === page ? 'now' : ''}" data-page="${k}">${t}</button>`).join('')}</div><div class="form">${forms[page]()}</div></div>` });
}

function search() {
  show({ title: 'Suchen', width: 480, focus: 'find', buttons: [['Schließen', hide]], body: () => `<div class="in"><input class="inp" id="find" aria-label="Suchen" placeholder="Datei, Server oder Befehl" autocomplete="off"><div class="lbox" id="hits" style="height:210px;flex:none"></div></div>` });
  drawHits('');
}
let hits = [], hitAt = 0;
function drawHits(text) {
  const all = [...['pc', 'srv'].flatMap((side) => (side === 'srv' && !S.live ? [] : visible(side)).map((f) => ({ i: f.k, n: f.n, w: side === 'pc' ? 'Dieser PC' : S.cur, run: () => { Object.assign(S, { side, sel: [f.n], anchor: f.n }); draw(); } }))),
    ...SERVERS.map((s) => ({ i: 'server', n: s.n, w: 'Server', run: () => connect(s.n) })),
    ...Object.values(CMD).filter((c) => c.icon && c.label !== 'Suchen' && (!c.can || c.can())).map((c) => ({ i: c.icon, n: typeof c.label === 'function' ? c.label() : c.label, w: 'Befehl', run: c.run }))];
  hits = all.filter((x) => x.n.toLowerCase().includes(text.trim().toLowerCase())).slice(0, 40);
  hitAt = clamp(hitAt, 0, Math.max(0, hits.length - 1));
  $('hits').innerHTML = hits.map((h, i) => `<button class="srow ${i === hitAt ? 'now' : ''}" data-hit="${i}" tabindex="-1">${icon(h.i, { dir: 1, code: 1, img: 1, txt: 1, cfg: 1 }[h.i] ? 'k-' + h.i : '')}<span class="cut grow">${esc(h.n)}</span><span class="mu">${esc(h.w)}</span></button>`).join('') || '<div class="void">Nichts gefunden. Prüfe die Schreibweise oder such nach einem Teil des Namens.</div>';
  $('hits').querySelector('.now')?.scrollIntoView({ block: 'nearest' });
}
function runHit(i) { const h = hits[i]; if (h) { hide(); h.run(); } }
