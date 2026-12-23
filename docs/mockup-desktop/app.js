// Commands, menus, drawing of the frame and all events.
const THEMES = [['dark', 'Graphit'], ['auber', 'Aubergine'], ['light', 'Hell']], ROWS = [['tight', 'Kompakt'], ['normal', 'Normal']];
const set = (o) => () => { Object.assign(S, o); draw(); };
const has = (side) => () => S.live && S.sel.length > 0 && S.side === side;
const some = () => S.sel.length > 0 && (S.side === 'pc' || S.live);
const active = () => S.q.filter((x) => ['wait', 'run'].includes(x.state));
const toggleTab = (tab) => set(S.dock && S.tab === tab ? { dock: false } : { dock: true, tab })();

const CMD = {
  newTab: { label: 'Neuer Tab', icon: 'plus', key: 'Strg+T', run: () => addTab() },
  closeTab: { label: 'Tab schließen', key: 'Strg+W', run: () => closeTab(tabAt) },
  nextTab: { label: 'Nächster Tab', key: 'Strg+Tab', can: () => TABS.length > 1, run: () => showTab((tabAt + 1) % TABS.length) },
  servers: { label: 'Server verwalten', icon: 'server', key: 'Strg+S', run: () => manager() },
  newServer: { label: 'Neuer Server', icon: 'plus', run: () => { let n = 'Neuer Server', i = 2; while (SERVERS.some((s) => s.n === n)) n = `Neuer Server ${i++}`; SERVERS.push({ ...server(n, 'SFTP', '', '', 'pw', 'new'), local: '', remote: '' }); draw(); manager(n); } },
  import: { label: 'Aus FileZilla übernehmen', icon: 'download', run: importBox },
  settings: { label: 'Einstellungen', icon: 'cfg', key: 'Strg+,', run: () => settings() },
  quit: { label: 'Beenden', key: 'Alt+F4', run: () => {} },
  uploadAll: { label: () => 'Alle Änderungen hochladen', icon: 'all', key: 'Strg+Umschalt+U', can: () => pending().length > 0, run: () => send(pending().map((f) => f.n), true) },
  upload: { label: 'Hochladen', icon: 'upload', key: 'Strg+U', can: has('pc'), run: () => sendSafely(true) },
  download: { label: 'Herunterladen', icon: 'download', key: 'Strg+D', can: has('srv'), run: () => sendSafely(false) },
  edit: { label: 'Bearbeiten', icon: 'edit', key: 'F4', can: () => has('srv')() && S.sel.length === 1 && !['dir', 'img'].includes(listing('srv').find((f) => f.n === S.sel[0])?.k), run: () => set({ edit: S.sel[0] })() },
  rename: { label: 'Umbenennen', icon: 'rename', key: 'F2', can: () => some() && S.sel.length === 1, run: () => startRename(S.sel[0]) },
  del: { label: 'Löschen', icon: 'trash', key: 'Entf', can: some, run: askDelete },
  folder: { label: 'Neuer Ordner', icon: 'folder', key: 'Strg+Umschalt+N', can: () => S.side === 'pc' || S.live, run: newFolder },
  selectAll: { label: 'Alles auswählen', key: 'Strg+A', run: () => set({ sel: visible(S.side).map((f) => f.n) })() },
  find: { label: 'Suchen', icon: 'find', key: 'Strg+K', run: search },
  refresh: { label: 'Aktualisieren', icon: 'refresh', key: 'F5', run: () => draw() },
  sidebar: { label: 'Serverliste', on: () => S.sidebar, run: () => set({ sidebar: !S.sidebar })() },
  queue: { label: 'Übertragungen', on: () => S.dock && S.tab === 'queue', run: () => toggleTab('queue') },
  term: { label: 'Terminal', icon: 'term', key: 'Strg+Ö', on: () => S.dock && S.tab === 'term', can: () => S.live && current().proto === 'SFTP', run: () => toggleTab('term') },
  hidden: { label: 'Versteckte Dateien', key: 'Strg+H', on: () => S.hidden, run: () => set({ hidden: !S.hidden })() },
  disconnect: { label: 'Verbindung trennen', can: () => S.live, run: () => set({ live: false, sel: [], edit: '', side: 'pc' })() },
  cancel: { label: 'Alle abbrechen', can: () => active().length > 0, run: () => { active().forEach((x) => { x.state = 'stop'; }); draw(); } },
  clear: { label: 'Fertige entfernen', can: () => S.q.length > active().length, run: () => set({ q: active() })() },
  keys: { label: 'Tastenkürzel', run: () => settings('keys') },
  about: { label: 'Über Sluice', run: () => show({ title: 'Über Sluice', width: 340, body: () => '<div class="in"><h2 style="font-weight:600">Sluice 0.3.0</h2><p class="mu">SFTP, FTPS und FTP für Windows.</p></div>', buttons: [['OK', hide, 'pri']] }) },
};
const radio = (key, list) => list.map(([v, label]) => ({ label, radio: true, on: () => S[key] === v, run: set({ [key]: v }) }));
const MENUS = [
  ['Datei', () => ['newTab', 'closeTab', '-', 'servers', 'newServer', 'import', '-', 'settings', '-', 'quit']],
  ['Bearbeiten', () => ['edit', 'rename', 'del', 'folder', '-', 'selectAll', 'find']],
  ['Ansicht', () => ['sidebar', 'queue', 'term', 'hidden', '-', 'nextTab', '-', { head: 'Farbschema' }, ...radio('theme', THEMES), '-', { head: 'Zeilenhöhe' }, ...radio('row', ROWS), '-', 'refresh']],
  ['Server', () => [...SERVERS.map((s) => ({ label: s.n, radio: true, on: () => S.live && s.n === S.cur, run: () => connect(s.n) })), '-', 'disconnect', 'servers']],
  ['Übertragung', () => ['uploadAll', '-', 'upload', 'download', '-', 'cancel', 'clear']],
  ['Hilfe', () => ['keys', 'about']],
];
const TOOLS = ['servers', '-', 'uploadAll', '-', 'upload', 'download', '-', 'edit', 'rename', 'del', 'folder', '-', 'refresh', 'term'];

function sendSafely(up) {
  const risky = S.sel.filter((n) => { const f = listing('pc')?.find((x) => x.n === n); return f && status(f) === (up ? 'srv' : 'chg'); });
  const run = () => send(S.sel, up);
  if (!risky.length) return run();
  confirmBox(risky.length === 1 ? `${risky[0]} überschreiben?` : `${risky.length} Dateien überschreiben?`, up ? 'Auf dem Server liegt eine neuere Fassung. Wenn du hochlädst, gehen die Änderungen dort verloren.' : 'Auf diesem PC liegt eine neuere Fassung. Wenn du herunterlädst, gehen deine lokalen Änderungen verloren.', 'Überschreiben', run);
}
function askDelete() {
  const pc = S.side === 'pc', n = S.sel.length, from = pc ? '' : ` von ${S.cur}`;
  confirmBox(n === 1 ? `${S.sel[0]}${from} löschen?` : `${n} Einträge${from} löschen?`, pc ? 'Sluice verschiebt die Auswahl in den Windows-Papierkorb.' : 'Auf dem Server gibt es keinen Papierkorb. Das lässt sich nicht rückgängig machen.', pc ? 'In den Papierkorb' : 'Endgültig löschen', () => {
    FILES[S.side][S.path[S.side]] = listing(S.side).filter((f) => !S.sel.includes(f.n));
    set({ sel: [] })();
  }, 'danger');
}

function drawMenubar() { $('menubar').innerHTML = MENUS.map(([t], i) => `<button role="menuitem" aria-haspopup="true" aria-expanded="${menuFrom === i}" data-top="${i}">${t}</button>`).join(''); }
function drawTools() {
  const n = pending().length;
  $('tools').innerHTML = TOOLS.map((id) => {
    if (id === '-') return '<span class="sep"></span>';
    const c = CMD[id], text = { servers: 'Server', uploadAll: 'Alle hochladen' }[id] || c.label;
    return `<button class="tb ${{ servers: '', uploadAll: 'go', upload: '', download: '', term: '' }[id] ?? 'opt'}" data-cmd="${id}" title="${typeof c.label === 'function' ? c.label() : c.label}${c.key ? ` (${c.key})` : ''}" ${c.on ? `aria-pressed="${c.on()}"` : ''} ${c.can && !c.can() ? 'disabled' : ''}>${icon(c.icon)}<span>${text}</span>${id === 'uploadAll' && n ? `<em>${n}</em>` : ''}</button>`;
  }).join('') + `<button class="find" data-cmd="find">${icon('find')}<span>Suchen</span><span>Strg+K</span></button>`;
}
function drawServers() {
  $('servers').innerHTML = `<div class="cap">Server<span class="grow"></span><button class="ib" data-cmd="newServer" aria-label="Neuer Server" title="Neuer Server">${icon('plus')}</button></div>` + SERVERS.map((s) => `<button class="srow ${s.n === S.cur ? 'now' : ''}" data-connect="${esc(s.n)}" data-server="${esc(s.n)}" title="${esc(`${s.user}@${s.host}`)}">${icon('server')}<span class="cut grow">${esc(s.n)}</span>${TABS.some((t) => t.live && t.cur === s.n) ? '<span class="dot"></span>' : ''}</button>`).join('');
}
const QSTATE = { wait: 'Wartet', stop: 'Abgebrochen' };
function drawDock() {
  const queue = S.tab === 'queue', n = active().length, tab = (id, t) => `<button class="tab" role="tab" aria-selected="${S.tab === id}" data-tab="${id}">${t}</button>`;
  if (!queue && $('dock').querySelector('.term') && document.activeElement?.id === 'line') return;
  const row = (x) => `<div class="row"><span class="name">${icon(x.up ? 'upload' : 'download')}<span class="cut">${esc(x.n)}</span></span><span>${esc(x.server.n)}</span><span>${esc(x.to)}</span><span class="r">${x.s ? size(x.s) : ''}</span><span class="prog ${x.state === 'done' ? 'full' : ''}" style="--p:${x.p}%"><i></i><span>${x.p} %</span></span><span>${QSTATE[x.state] || (x.state === 'run' ? 'Überträgt' : x.up ? 'Hochgeladen' : 'Heruntergeladen')}</span></div>`;
  const small = (id) => `<button class="tb" data-cmd="${id}" ${CMD[id].can() ? '' : 'disabled'}>${CMD[id].label}</button>`;
  const prompt = `<span class="ok">${esc(current().user)}@${esc(S.cur)}</span>:<span style="color:var(--ac)">${esc(S.path.srv)}</span>$`;
  const at = $('dock').querySelector('.rows')?.scrollTop;
  $('dock').innerHTML = `<div class="tabs" role="tablist">${tab('queue', 'Übertragungen' + (n ? ` (${n})` : ''))}${CMD.term.can() ? tab('term', 'Terminal') : ''}<span class="grow"></span>${queue ? small('clear') + small('cancel') : ''}<button class="ib" data-hide aria-label="Bereich ausblenden" title="Bereich ausblenden">${icon('close')}</button></div>` + (queue
    ? `<div class="head"><span>Datei</span><span>Server</span><span>Ziel</span><span class="r">Größe</span><span>Fortschritt</span><span>Status</span></div><div class="rows">${S.q.map(row).join('') || '<div class="void">Noch nichts übertragen. Wähle Dateien aus und klicke auf Hochladen oder Herunterladen.</div>'}</div>`
    : `<div class="term mono">${S.term.map(([a, b]) => `<div>${prompt} ${esc(a)}</div><div class="mu">${esc(b)}</div>`).join('')}<form id="shell"><span>${prompt}</span><input id="line" aria-label="Befehl" autocomplete="off" spellcheck="false"></form></div>`);
  const box = $('dock').querySelector('.rows');
  if (!box) return;
  box.scrollTop = at || 0;
  $('dock').querySelector('.head').style.paddingRight = box.offsetWidth - box.clientWidth + 'px';
}
function drawStatus() {
  const s = current(), n = pending().length, run = active();
  const compare = S.edit ? `${esc(S.edit)} ist im Editor offen. Beim Speichern lädt Sluice sie hoch.` : !linked() ? 'Diese Ordner werden nicht verglichen' : n ? `${many(n, 'Eintrag ist', 'Einträge sind')} neu oder geändert` : run.length ? 'Änderungen werden übertragen' : 'Server ist auf dem neuesten Stand';
  $('status').innerHTML = `<span><i class="dot ${S.live ? '' : 'off'}"></i>${S.live ? `Verbunden mit ${esc(s.host)}` : 'Nicht verbunden'}</span>${S.live ? `<span class="${s.proto === 'FTP' ? 'bad' : ''}">${s.proto}, ${s.proto === 'FTP' ? 'unverschlüsselt' : 'verschlüsselt'}</span><span>${compare}</span>` : ''}<span class="grow"></span>${run.length ? `<span>${many(run.length, 'Datei wird', 'Dateien werden')} übertragen</span>` : ''}`;
}
function draw() {
  const list = document.activeElement?.dataset?.list;
  if (S.tab === 'term' && !CMD.term.can()) S.tab = 'queue';
  $('win').className = `win t-${S.theme} a-${S.accent} f-${S.font} r-${S.row} ${S.sidebar ? '' : 'no-side'}`;
  $('win').style.setProperty('--z', zoom());
  document.querySelector('.work').className = `work ${S.dock ? '' : 'no-dock'} ${S.panes}`;
  document.title = `${tabName(TABS[tabAt])} - Sluice`;
  drawMenubar(); drawTabs(); drawTools(); drawServers(); drawPane('pc'); drawPane('srv'); drawDock(); drawStatus();
  if (list) $(list).querySelector('.rows')?.focus({ preventScroll: true });
}

const near = (e, attr) => e.target.closest?.(`[data-${attr}]`)?.dataset[attr];
const run = (id) => { const c = CMD[id]; if (!c.can || c.can()) c.run(); };
addEventListener('click', (e) => {
  const d = e.target.closest('[data-menu],[data-top],[data-cmd],[data-close],[data-act],[data-connect],[data-up],[data-sort],[data-tab],[data-hide],[data-manage],[data-remove],[data-page],[data-hit],[data-show],[data-shut]')?.dataset;
  if (!d || d.top !== undefined) return;
  if (d.menu) { const m = menuItems[d.menu]; closeMenu(); (typeof m === 'string' ? CMD[m] : m).run(); }
  else if (d.cmd) run(d.cmd);
  else if ('close' in d) { hide(); draw(); }
  else if (d.act) DLG.buttons[d.act][1]();
  else if (d.connect) connect(d.connect);
  else if (d.show) showTab(+d.show);
  else if (d.shut) closeTab(+d.shut);
  else if (d.up) goUp(d.up);
  else if (d.sort) { const [side, k] = d.sort.split(' '), old = S.sort[side]; S.sort[side] = [k, old[0] === k ? -old[1] : 1]; draw(); }
  else if (d.tab) { set({ tab: d.tab })(); $('line')?.focus(); }
  else if ('hide' in d) set({ dock: false })();
  else if (d.manage) manager(d.manage);
  else if (d.remove) confirmBox(`${d.remove} entfernen?`, 'Sluice vergisst den Server und sein gespeichertes Passwort. Auf dem Server ändert sich nichts.', 'Entfernen', () => { SERVERS.splice(SERVERS.findIndex((s) => s.n === d.remove), 1); TABS.filter((t) => t.cur === d.remove).forEach(dropTab); draw(); manager(); }, 'danger');
  else if (d.page) settings(d.page);
  else if (d.hit) runHit(+d.hit);
});
addEventListener('pointerdown', (e) => {
  const top = near(e, 'top'), drag = near(e, 'drag'), row = near(e, 'row'), side = near(e, 'list');
  if (top !== undefined) { const i = +top; menuFrom === i ? closeMenu() : openTop(i); return e.preventDefault(); }
  if (!e.target.closest('.menu')) closeMenu();
  if (drag) return startDrag(e, drag);
  if (!side || e.target.id === 'rename') return;
  if (S.ren) endRename(true);
  if (row === undefined) Object.assign(S, { side, sel: [] });
  else if (!(S.side === side && S.sel.includes(row) && !e.ctrlKey && !e.shiftKey)) pick(side, row, e);
  drawSelection();
});
/** Marks rows in place, so that a drag or double click keeps its element. */
function drawSelection() {
  document.querySelectorAll('.pane').forEach((p) => p.classList.toggle('act', p.id === S.side));
  ['pc', ...(S.live ? ['srv'] : [])].forEach((side) => { $(side).querySelector('.foot').textContent = summary(side); });
  document.querySelectorAll('[data-row]').forEach((r) => { const on = r.closest('.pane').id === S.side && S.sel.includes(r.dataset.row); r.classList.toggle('on', on); r.ariaSelected = on; });
  drawTools();
}
addEventListener('pointerup', (e) => { if (near(e, 'list') && !S.ren && !e.ctrlKey && !e.shiftKey && e.button === 0 && near(e, 'row') !== undefined && S.sel.length > 1) { S.sel = [near(e, 'row')]; draw(); } });
addEventListener('dblclick', (e) => { const n = near(e, 'row'); if (n !== undefined && e.target.id !== 'rename') open(near(e, 'list'), n); });
function startDrag(e, what) {
  const [kind, side, i] = what.split(' '), z = zoom(), panes = $('panes').getBoundingClientRect(), work = document.querySelector('.work');
  if (kind === 'split') return dragSize(e, (x) => work.style.setProperty('--split', clamp(x - panes.left / z, 260, panes.width / z - 260) + 'px'));
  if (kind === 'dock') return dragSize(e, (_, y) => work.style.setProperty('--dock', clamp(innerHeight / z - y - 24, 80, 420) + 'px'));
  const start = e.clientX / z, now = parseFloat(getComputedStyle($(side)).getPropertyValue('--w' + i));
  dragSize(e, (x) => $(side).style.setProperty('--w' + i, clamp(now + start - x, 56, 260) + 'px'));
}
addEventListener('contextmenu', (e) => {
  const side = near(e, 'list');
  const tab = near(e, 'tabmenu'), name = near(e, 'server');
  e.preventDefault();
  if (tab !== undefined) return openMenu(tabMenu(+tab), e.clientX, e.clientY);
  if (name) return openMenu(serverMenu(name), e.clientX, e.clientY);
  if (!side) return;
  openMenu(near(e, 'row') === undefined ? ['folder', 'selectAll', '-', 'refresh'] : side === 'pc' ? ['upload', '-', 'rename', 'del', '-', 'folder'] : ['download', 'edit', '-', 'rename', 'del', '-', 'folder'], e.clientX, e.clientY);
});
$('menubar').addEventListener('pointerover', (e) => { const t = near(e, 'top'); if (menuFrom !== null && t !== undefined && +t !== menuFrom) openTop(+t); });

let dragged = '';
const target = (e) => { const p = e.target.closest?.('.pane')?.id; return p && dragged && p !== dragged && S.live ? p : ''; };
const mark = (id) => document.querySelectorAll('.pane').forEach((p) => p.classList.toggle('drop', p.id === id));
addEventListener('dragstart', (e) => { dragged = near(e, 'list') || ''; e.dataTransfer.setData('text/plain', S.sel.join('\n')); });
addEventListener('dragover', (e) => { mark(target(e)); if (target(e)) e.preventDefault(); });
addEventListener('drop', (e) => { if (target(e)) { e.preventDefault(); sendSafely(dragged === 'pc'); } });
addEventListener('dragend', () => { dragged = ''; mark(''); });

addEventListener('change', (e) => {
  const { field, set: key } = e.target.dataset;
  if (field) changeServer(field, e.target.value);
  else if (key) { S[key] = e.target.type === 'checkbox' ? e.target.checked : e.target.value; draw(); }
  else if (e.target.type === 'checkbox') DLG?.check?.(e.target.checked, e.target.id);
});
addEventListener('input', (e) => { if (e.target.id === 'find') { hitAt = 0; drawHits(e.target.value); } });
addEventListener('focusout', (e) => { if (e.target.id === 'rename' && S.ren) setTimeout(() => S.ren && !DLG && endRename(true)); });
addEventListener('submit', (e) => {
  e.preventDefault();
  const text = $('line').value.trim(), names = () => visible('srv').map((f) => f.n).join('  ');
  if (text === 'clear') S.term = [];
  else if (text) S.term.push([text, { ls: names(), pwd: S.path.srv, whoami: current().user }[text] ?? `bash: ${text.split(' ')[0]}: command not found`]);
  $('line').blur();
  drawDock();
  $('line').focus();
});

const SHORT = { 'ctrl+t': 'newTab', 'ctrl+w': 'closeTab', 'ctrl+tab': 'nextTab', 'ctrl+s': 'servers', 'ctrl+,': 'settings', 'ctrl+shift+u': 'uploadAll', 'ctrl+u': 'upload', 'ctrl+d': 'download', f4: 'edit', f2: 'rename', delete: 'del', 'ctrl+shift+n': 'folder', 'ctrl+a': 'selectAll', 'ctrl+k': 'find', 'ctrl+ö': 'term', 'ctrl+h': 'hidden' };
addEventListener('keydown', (e) => {
  const k = e.key.toLowerCase(), id = e.target.id, menu = $('layer').firstChild, typing = /INPUT|SELECT/.test(e.target.tagName);
  if (menu) {
    if (k === 'escape') closeMenu();
    else if (k === 'arrowdown' || k === 'arrowup') moveInMenu(k === 'arrowdown' ? 1 : -1);
    else if (menuFrom !== null && (k === 'arrowright' || k === 'arrowleft')) openTop((menuFrom + (k === 'arrowright' ? 1 : MENUS.length - 1)) % MENUS.length);
    else return;
    return e.preventDefault();
  }
  if (id === 'rename') { if (k === 'enter' || k === 'escape') { e.preventDefault(); endRename(k === 'enter'); } return; }
  if (e.target.dataset?.path) { if (k === 'enter') typed(e.target.dataset.path, e.target.value); if (k === 'escape') draw(); return; }
  if (e.target.dataset?.top && (k === 'enter' || k === ' ' || k === 'arrowdown')) { e.preventDefault(); openTop(+e.target.dataset.top); return moveInMenu(1); }
  if (DLG) return dialogKey(e, k, id);
  const short = SHORT[(e.ctrlKey ? 'ctrl+' : '') + (e.shiftKey ? 'shift+' : '') + k];
  if (short && !(typing && !e.ctrlKey) && !(typing && k === 'a')) { e.preventDefault(); return run(short); }
  if (e.target.dataset?.list) listKey(e, k);
});
function dialogKey(e, k, id) {
  if (k === 'escape') { hide(); draw(); }
  else if (id === 'find' && k === 'enter') { e.preventDefault(); runHit(hitAt); }
  else if (id === 'find' && (k === 'arrowdown' || k === 'arrowup')) { e.preventDefault(); hitAt += k === 'arrowdown' ? 1 : -1; drawHits(e.target.value); }
  else if (k === 'tab') {
    const all = [...$('modal').querySelectorAll('button:enabled,input:enabled,select')], end = e.shiftKey ? all[0] : all.at(-1);
    if (document.activeElement === end) { e.preventDefault(); (e.shiftKey ? all.at(-1) : all[0]).focus(); }
  }
}
function listKey(e, k) {
  const side = e.target.dataset.list, names = visible(side).map((f) => f.n), at = names.indexOf(S.sel.at(-1));
  if (k === 'arrowdown' || k === 'arrowup') { const n = names[S.side !== side || at < 0 ? 0 : clamp(at + (k === 'arrowdown' ? 1 : -1), 0, names.length - 1)]; if (n) Object.assign(S, { side, sel: [n], anchor: n }); draw(); $(side).querySelector('.row.on')?.scrollIntoView({ block: 'nearest' }); }
  else if (k === 'enter' && S.sel.length === 1) open(side, S.sel[0]);
  else if (k === 'backspace') goUp(side);
  else if (k === 'escape') set({ sel: [] })();
  else return;
  e.preventDefault();
}
addEventListener('resize', () => { closeMenu(); $('win').style.setProperty('--z', zoom()); });
draw();
