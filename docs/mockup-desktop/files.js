// The two file lists: comparing, selecting, changing and transferring.
const SEP = { pc: '\\', srv: '/' }, OTHER = { pc: 'srv', srv: 'pc' };
const join = (side, p, n) => (p.endsWith(SEP[side]) ? p : p + SEP[side]) + n;
const listing = (side, p = S.path[side]) => FILES[side][p];
const isHidden = (n) => n.startsWith('.');
const isTop = (side) => S.path[side] === (side === 'pc' ? 'C:\\' : '/');
/** Path below the linked folder, or null outside of it. */
const below = (side, p = S.path[side]) => (p === ROOT[side] ? '' : p.startsWith(ROOT[side] + SEP[side]) ? p.slice(ROOT[side].length).replaceAll('\\', '/') : null);
const linked = () => S.live && below('pc') !== null && below('pc') === below('srv');

function status(f) {
  if (!linked() || isHidden(f.n)) return '';
  const there = (listing('srv') || []).find((x) => x.n === f.n);
  if (S.q.some((x) => x.server === current() && x.up && x.n === f.n && x.src === S.path.pc && ['wait', 'run'].includes(x.state))) return '';
  if (!there) return 'new';
  if (f.k === 'dir' || (f.s === there.s && f.d === there.d)) return '';
  return f.d >= there.d ? 'chg' : 'srv';
}
const STATUS = { new: 'Neu', chg: 'Geändert', srv: 'Server neuer' };
const pending = () => (listing('pc') || []).filter((f) => ['new', 'chg'].includes(status(f)));

function visible(side) {
  const [key, way] = S.sort[side];
  const val = (f) => (key === 'st' ? STATUS[status(f)] || '~' : f[key]);
  return (listing(side) || []).filter((f) => S.hidden || !isHidden(f.n)).sort((a, b) =>
    (b.k === 'dir') - (a.k === 'dir') || way * (typeof val(a) === 'number' ? val(a) - val(b) : val(a).localeCompare(val(b), 'de')) || a.n.localeCompare(b.n, 'de'));
}

function go(side, path) {
  const pair = linked(), o = OTHER[side];
  S.path[side] = path;
  const rel = below(side);
  if (pair && rel !== null) S.path[o] = ROOT[o] + (o === 'pc' ? rel.replaceAll('/', '\\') : rel);
  Object.assign(S, { side, sel: [], anchor: '', ren: null });
  draw();
}
function goUp(side) {
  if (isTop(side)) return;
  const p = S.path[side], at = p.lastIndexOf(SEP[side]);
  go(side, side === 'pc' && at === 2 ? 'C:\\' : p.slice(0, at) || '/');
}
function typed(side, text) {
  const p = text.trim().replace(/(.)[\\/]+$/, '$1').replace(/^c:$/i, 'C:\\');
  if (FILES[side][p]) go(side, p);
  else note('Diesen Ordner gibt es nicht.', `${text} wurde nicht gefunden. Prüfe die Schreibweise.`);
}
function open(side, n) {
  const f = listing(side).find((x) => x.n === n);
  if (f.k === 'dir') go(side, join(side, S.path[side], n));
  else if (side === 'srv') CMD.edit.run();
}
function pick(side, n, e) {
  const names = visible(side).map((f) => f.n);
  if (e.shiftKey && S.side === side && S.anchor) {
    const [a, b] = [names.indexOf(S.anchor), names.indexOf(n)].sort((x, y) => x - y);
    S.sel = names.slice(a, b + 1);
  } else {
    const same = S.side === side && e.ctrlKey;
    S.sel = !same ? [n] : S.sel.includes(n) ? S.sel.filter((x) => x !== n) : [...S.sel, n];
    S.anchor = n;
  }
  S.side = side;
}

function summary(side) {
  const files = visible(side), chosen = S.side === side ? files.filter((f) => S.sel.includes(f.n)) : [], sum = chosen.reduce((a, f) => a + f.s, 0);
  return many(files.length, 'Eintrag', 'Einträge') + (chosen.length ? `, ${nr(chosen.length)} ausgewählt${sum ? ` (${size(sum)})` : ''}` : '');
}
function drawPane(side) {
  const el = $(side), pc = side === 'pc', at = el.querySelector('.rows')?.scrollTop, list = listing(side), files = visible(side);
  el.className = 'pane' + (S.side === side ? ' act' : '');
  const bar = `<div class="addr">${icon(pc ? 'pc' : 'server')}<b class="cut">${pc ? 'Dieser PC' : esc(S.cur || 'Server')}</b>
    <button class="ib" data-up="${side}" aria-label="Übergeordneter Ordner" title="Übergeordneter Ordner" ${isTop(side) || (!pc && !S.live) ? 'disabled' : ''}>${icon('up')}</button>
    <input class="inp" id="path-${side}" data-path="${side}" aria-label="Ordner" spellcheck="false" value="${esc(!pc && !S.live ? '' : S.path[side])}" ${!pc && !S.live ? 'disabled' : ''}></div>`;
  if (!pc && !S.live) {
    const pick = (n, text) => `<button class="btn" data-connect="${esc(n)}">${esc(text)}</button>`;
    const ways = S.cur ? 'Nicht verbunden' + pick(S.cur, `Mit ${S.cur} verbinden`) : 'Womit möchtest du dich verbinden?' + `<div class="ways">${SERVERS.map((s) => pick(s.n, s.n)).join('')}</div>`;
    el.innerHTML = bar + `<div class="rows"><div class="void">${ways}</div></div><div class="foot"></div>`;
    return;
  }
  const cols = [['n', 'Name'], ['s', 'Größe', 'r'], ['d', 'Geändert'], ...(pc ? [['st', 'Status']] : [])];
  const head = cols.map(([k, t, c = ''], i) => `<button class="${c}" data-sort="${side} ${k}">${i ? `<span class="grip" data-drag="col ${side} ${i}"></span>` : ''}${t}${S.sort[side][0] === k ? icon(S.sort[side][1] > 0 ? 'asc' : 'desc') : ''}</button>`).join('');
  const row = (f) => {
    const st = pc && status(f), on = S.side === side && S.sel.includes(f.n), ren = S.ren?.side === side && S.ren.n === f.n;
    const name = ren ? `<input class="rename" id="rename" aria-label="Neuer Name" value="${esc(f.n)}">` : `<span class="cut">${esc(f.n)}</span>${!pc && S.edit === f.n ? '<span class="ok cut">im Editor offen</span>' : ''}`;
    return `<div class="row ${on ? 'on' : ''} ${isHidden(f.n) ? 'dim' : ''}" role="option" aria-selected="${on}" ${ren ? '' : 'draggable="true"'} data-row="${esc(f.n)}"><span class="name">${icon(f.k, 'k-' + f.k)}${name}</span><span class="r">${f.k === 'dir' ? '' : size(f.s)}</span><span>${when(f.d)}</span>${pc ? `<span class="s-${st}">${STATUS[st] || ''}</span>` : ''}</div>`;
  };
  const empty = !list ? 'Diesen Ordner gibt es hier noch nicht.' : 'Dieser Ordner ist leer.';
  el.innerHTML = `${bar}<div class="head">${head}</div>
    <div class="rows" tabindex="0" role="listbox" aria-multiselectable="true" aria-label="Dateien ${pc ? 'auf diesem PC' : 'auf dem Server'}" data-list="${side}">${files.map(row).join('') || `<div class="void">${empty}</div>`}</div>
    <div class="foot">${summary(side)}</div>`;
  const rows = el.querySelector('.rows');
  rows.scrollTop = at || 0;
  el.querySelector('.head').style.paddingRight = rows.offsetWidth - rows.clientWidth + 'px';
}

function startRename(n) {
  S.ren = { side: S.side, n };
  draw();
  const el = $('rename'), dot = n.lastIndexOf('.');
  el.focus();
  el.setSelectionRange(0, dot > 0 ? dot : n.length);
}
function endRename(keep) {
  if (!S.ren) return;
  const { side, n } = S.ren, to = $('rename').value.trim(), list = listing(side);
  S.ren = null;
  const err = !to ? 'Gib einen Namen ein.' : /[\\/:*?"<>|]/.test(to) ? 'Diese Zeichen sind nicht erlaubt: \\ / : * ? " < > |' : to !== n && list.some((f) => f.n === to) ? 'Eine Datei mit diesem Namen gibt es hier schon.' : '';
  if (keep && !err && to !== n) {
    list.find((f) => f.n === n).n = to;
    S.sel = [to];
    if (S.edit === n && side === 'srv') S.edit = to;
  }
  draw();
  if (keep && err) note('Umbenennen nicht möglich', err);
  else $(side).querySelector('.rows').focus();
}
function newFolder() {
  const list = (FILES[S.side][S.path[S.side]] ||= []);
  let n = 'Neuer Ordner', i = 2;
  while (list.some((f) => f.n === n)) n = `Neuer Ordner (${i++})`;
  list.push(dir(n, D.now));
  S.sel = [n];
  startRename(n);
}

let timer = 0;
function send(names, up) {
  const from = up ? 'pc' : 'srv', to = up ? 'srv' : 'pc', src = S.path[from], dst = S.path[to];
  const add = listing(from).filter((f) => names.includes(f.n)).map((f) => ({ server: current(), n: f.n, up, s: f.s, f, src, dst, to: dst, p: 0, state: 'wait' }));
  S.q = [...add, ...S.q.filter((x) => x.state !== 'wait' || x.server !== current() || !names.includes(x.n))];
  Object.assign(S, { dock: true, tab: 'queue', sel: [] });
  timer ||= setInterval(tick, 120);
  draw();
}
function tick() {
  const open = S.q.filter((x) => ['wait', 'run'].includes(x.state));
  let landed = false;
  open.slice(0, 3).forEach((x) => {
    x.state = 'run';
    x.p = Math.min(100, x.p + (x.s > 500 * KB ? 4 : 13));
    if (x.p < 100) return;
    x.state = 'done';
    landed = true;
    const disks = { pc: FILES.pc, srv: disk(x.server) }, side = x.up ? 'srv' : 'pc', list = (disks[side][x.dst] ||= []), at = list.findIndex((f) => f.n === x.n);
    list.splice(at < 0 ? list.length : at, at < 0 ? 0 : 1, { ...x.f });
    const inner = disks[x.up ? 'pc' : 'srv'][join(x.up ? 'pc' : 'srv', x.src, x.n)];
    if (x.f.k === 'dir' && inner) disks[side][join(side, x.dst, x.n)] = inner.map((f) => ({ ...f }));
  });
  if (!open.length) timer = clearInterval(timer) || 0;
  if (landed && !S.ren) draw();
  else { drawTabs(); drawDock(); drawStatus(); }
}
