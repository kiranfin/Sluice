const KIND = {
  dir: ['M2 4.4C2 3.6 2.6 3 3.4 3h2.7l1.6 1.8h4.9c.8 0 1.4.6 1.4 1.4v5.4c0 .8-.6 1.4-1.4 1.4H3.4C2.6 13 2 12.4 2 11.6z', 'currentColor'],
  code: ['M5.8 4.8L2.8 8l3 3.2M10.2 4.8l3 3.2-3 3.2', 'none'],
  img: ['M2.5 3.5h11v9h-11zM2.5 11l3.2-3.2 2.6 2.6 1.9-1.9 3.3 3.3', 'none'],
  txt: ['M3.5 4.5h9M3.5 8h9M3.5 11.5h5.5', 'none'],
  cfg: ['M2.5 5h5M11 5h2.5M2.5 11H5M8.5 11h5M9.2 3.3v3.4M6.8 9.3v3.4', 'none'],
  srv: ['M2.5 3h11v4h-11zM2.5 9h11v4h-11zM5 5h.01M5 11h.01', 'none'],
  cmd: ['M3 8h9M8.5 4.5L12 8l-3.500 3.500', 'none'],
};
const file = (n, k, s, d, changed) => ({ n, k, s, d, changed: !!changed });
const PC = [file('assets', 'dir', '14 Dateien', 'Heute, 18:55'), file('fonts', 'dir', '4 Dateien', '2. Dez.'), file('projekte', 'dir', '9 Dateien', 'Heute, 18:55'), file('index.html', 'code', '8,4 KB', 'Heute, 18:55', true), file('kontakt.html', 'code', '5,9 KB', 'Heute, 18:55', true), file('leistungen.html', 'code', '7,2 KB', 'Heute, 18:51'), file('vorschau.jpg', 'img', '1,8 MB', '20. Dez.'), file('404.html', 'code', '3,1 KB', '18. Dez.'), file('favicon.svg', 'img', '1,2 KB', '14. Nov.'), file('robots.txt', 'txt', '96 B', '14. Nov.'), file('sitemap.xml', 'code', '2,7 KB', '18. Dez.')];
const SRV = [file('assets', 'dir', '14 Dateien', '18. Dez.'), file('fonts', 'dir', '4 Dateien', '2. Dez.'), file('logs', 'dir', '6 Dateien', 'Heute, 19:40'), file('projekte', 'dir', '9 Dateien', '18. Dez.'), file('404.html', 'code', '3,1 KB', '18. Dez.'), file('favicon.svg', 'img', '1,2 KB', '14. Nov.'), file('index.html', 'code', '8,2 KB', '18. Dez.'), file('kontakt.html', 'code', '5,7 KB', '18. Dez.'), file('nginx.conf', 'cfg', '1,6 KB', 'Heute, 19:42'), file('robots.txt', 'txt', '96 B', '14. Nov.'), file('sitemap.xml', 'code', '2,7 KB', '18. Dez.')];
const SERVERS = [
  { n: 'web-01', addr: 'deploy@web-01.example.net', how: 'SFTP, Schlüssel', last: 'Verbunden', c: 'c1', state: 'on' },
  { n: 'staging', addr: 'stage@staging.example.net', how: 'SFTP, Passwort', last: 'Noch nie', c: 'c2', state: 'new' },
  { n: 'nas-keller', addr: 'admin@192.168.178.20', how: 'SFTP, Passwort', last: 'Gestern, 22:10', c: 'c3', state: 'changed' },
  { n: 'drucker', addr: 'scan@192.168.178.31', how: 'FTP, unverschlüsselt', last: '2. Dez.', c: 'c4', state: 'off', plain: true },
];
const FOUND = [{ n: 'shop-live', addr: 'shop@shop.example.net', how: 'SFTP, Passwort', c: 'c4' }, { n: 'blog', addr: 'blog@blog.example.net', how: 'FTPS, Passwort', c: 'c2' }, { n: 'backup', addr: 'backup@backup.example.net', how: 'SFTP, Schlüssel', c: 'c1' }];
const PORT = { SFTP: '22', FTPS: '21', FTP: '21' };
class Component extends DCLogic {
  constructor(p) {
    super(p);
    this.state = { view: 'files', cur: 'web-01', servers: SERVERS, pc: PC, srv: SRV, side: 'pc', sel: [], q: [], open: false, term: false, edit: '', dlg: null, text: '', pal: false, find: '', at: 0, imported: false, take: FOUND.map((f) => f.n), checked: false,
      proto: 'SFTP', auth: 'pw', host: '', user: '', err: '', nav: 'look', theme: 'dark', accent: 'plain', row: 'normal', font: 'geist', panes: 'two', dock: 'bottom', ...START };
    this.onKey = this.onKey.bind(this);
  }
  componentDidMount() { window.addEventListener('keydown', this.onKey); }
  componentWillUnmount() { window.removeEventListener('keydown', this.onKey); clearInterval(this.timer); }
  onKey(e) {
    const s = this.state, k = e.key.toLowerCase();
    if (e.ctrlKey && k === 'k') { e.preventDefault(); this.openPal(); }
    else if (k === 'escape') this.setState(s.pal ? { pal: false } : s.dlg ? { dlg: null } : { sel: [], open: false });
    else if (s.pal && (k === 'arrowdown' || k === 'arrowup')) { e.preventDefault(); const n = this.hits().length; if (n) this.setState({ at: (s.at + (k === 'arrowdown' ? 1 : n - 1)) % n }); }
    else if (s.pal && k === 'enter') { e.preventDefault(); const h = this.hits()[s.at]; if (h) h.go(); }
    else if (s.dlg && s.dlg.kind === 'ren' && k === 'enter') { e.preventDefault(); this.confirm(); }
  }
  focus(id) { setTimeout(() => { const el = document.getElementById(id); if (el) el.focus(); }, 30); }
  openPal() { this.setState({ pal: true, find: '', at: 0, dlg: null }); this.focus('pal'); }
  ask(dlg) { this.setState({ dlg, text: dlg.text || '' }); this.focus(dlg.kind === 'ren' ? 'ren' : 'no'); }
  connect(n) {
    const v = this.state.servers.find((x) => x.n === n), blocked = v.state === 'new' || v.state === 'changed';
    this.setState((s) => ({ cur: n, pal: false, checked: false, sel: [], view: blocked ? 'key' : 'files', servers: blocked ? s.servers : s.servers.map((x) => (x.n === n ? { ...x, state: 'on', last: 'Verbunden' } : x)) }));
  }
  trust() { this.setState((s) => ({ view: 'files', servers: s.servers.map((x) => (x.n === s.cur ? { ...x, state: 'on', last: 'Verbunden' } : x)) })); }
  quick() {
    const s = this.state, n = s.host.trim();
    if (!n) { this.setState({ err: 'Gib die Adresse deines Servers ein.' }); this.focus('host'); return; }
    const user = s.user.trim(), sftp = s.proto === 'SFTP';
    const v = { n, addr: (user ? user + '@' : '') + n, how: s.proto === 'FTP' ? 'FTP, unverschlüsselt' : s.proto + (s.auth === 'key' && sftp ? ', Schlüssel' : ', Passwort'), last: sftp ? 'Noch nie' : 'Verbunden', c: 'c3', state: sftp ? 'new' : 'on', plain: s.proto === 'FTP' };
    this.setState((t) => ({ servers: [...t.servers.filter((x) => x.n !== n), v], cur: n, host: '', user: '', err: '', view: sftp ? 'key' : 'files' }));
  }
  send(names, up) {
    if (!names.length) return;
    const from = up ? 'pc' : 'srv', to = up ? 'srv' : 'pc', still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const land = (s, q) => {
      const ready = q.filter((x) => x.p >= 100 && !x.done);
      let list = s[to], src = s[from];
      ready.filter((x) => x.up === up).forEach((x) => {
        const f = { ...file(x.n, x.k, x.size, 'Gerade eben') };
        list = list.some((r) => r.n === x.n) ? list.map((r) => (r.n === x.n ? f : r)) : [...list, f];
        src = src.map((r) => (r.n === x.n ? { ...r, changed: false } : r));
      });
      return { q: q.map((x) => (x.p >= 100 ? { ...x, done: true } : x)), [to]: list, [from]: src };
    };
    this.setState((s) => {
      const add = names.map((n, i) => { const f = s[from].find((r) => r.n === n); return { n, up, k: f.k, size: f.s, p: still ? 100 : -i * 12, done: false }; });
      return { ...land(s, [...add, ...s.q.filter((x) => !names.includes(x.n))]), sel: [], open: true, dlg: null, view: 'files' };
    });
    clearInterval(this.timer);
    if (!still) this.timer = setInterval(() => this.setState((s) => {
      const q = s.q.map((x) => (x.done ? x : { ...x, p: Math.min(100, x.p + 5) })), ready = q.every((x) => x.p >= 100);
      if (ready) clearInterval(this.timer);
      return { ...land(s, q), open: ready ? false : s.open };
    }), 110);
  }
  fetchSel() {
    const s = this.state, risky = s.sel.filter((n) => s.pc.some((r) => r.n === n && r.changed));
    if (!risky.length) return this.send(s.sel, false);
    this.ask({ kind: 'over', title: risky.length === 1 ? risky[0] + ' überschreiben?' : risky.length + ' Dateien überschreiben?', body: 'Auf diesem PC liegt eine neuere Fassung. Wenn du herunterlädst, gehen deine lokalen Änderungen verloren.', ok: 'Überschreiben' });
  }
  confirm() {
    const s = this.state, d = s.dlg;
    if (d.kind === 'over') return this.send(s.sel, false);
    if (d.kind === 'del') return this.setState({ [s.side]: s[s.side].filter((r) => !s.sel.includes(r.n)), sel: [], dlg: null, edit: s.side === 'srv' && s.sel.includes(s.edit) ? '' : s.edit });
    if (d.kind === 'imp') return this.setState({ dlg: null, imported: true, servers: [...s.servers, ...FOUND.filter((f) => s.take.includes(f.n)).map((f) => ({ ...f, last: 'Noch nie', state: 'new' }))] });
    const to = s.text.trim(), old = s.sel[0];
    if (to === old) return this.setState({ dlg: null });
    const err = !to ? 'Gib einen Namen ein.' : /[\\/:*?"<>|]/.test(to) ? 'Diese Zeichen sind nicht erlaubt: \\ / : * ? " < > |' : s[s.side].some((r) => r.n === to) ? 'Eine Datei mit diesem Namen gibt es hier schon.' : '';
    if (err) return this.setState({ dlg: { ...d, err } });
    this.setState({ [s.side]: s[s.side].map((r) => (r.n === old ? { ...r, n: to } : r)), sel: [to], dlg: null, edit: s.side === 'srv' && s.edit === old ? to : s.edit });
  }
  status(r) { const s = this.state, busy = s.q.some((x) => x.n === r.n && x.up && !x.done); return busy ? '' : !s.srv.some((x) => x.n === r.n) ? 'Neu' : r.changed ? 'Geändert' : ''; }
  pending() { return this.state.pc.filter((r) => this.status(r)).map((r) => r.n); }
  hits() {
    const s = this.state, go = (o) => () => this.setState({ pal: false, ...o });
    const all = [
      ...(this.pending().length ? [{ k: 'cmd', n: 'Alle Änderungen hochladen', w: 'Befehl', go: () => { this.setState({ pal: false }); this.send(this.pending(), true); } }] : []),
      { k: 'cmd', n: s.term ? 'Terminal ausblenden' : 'Terminal einblenden', w: 'Befehl', go: go({ term: !s.term, view: 'files' }) }, { k: 'cmd', n: 'Einstellungen', w: 'Befehl', go: go({ view: 'settings' }) },
      ...s.servers.map((v) => ({ k: 'srv', n: v.n, w: 'Server', go: () => this.connect(v.n) })),
      ...['srv', 'pc'].flatMap((side) => s[side].map((r) => ({ k: r.k, n: r.n, w: side === 'pc' ? 'Dieser PC' : 'Auf ' + s.cur, go: go({ view: 'files', side, sel: [r.n] }) })))];
    return all.filter((x) => x.n.toLowerCase().includes(s.find.trim().toLowerCase())).slice(0, 7);
  }
  renderVals() {
    const s = this.state, set = (o) => () => this.setState(o), icon = (k) => ({ k: 'tile k-' + k, d: KIND[k][0], f: KIND[k][1] });
    const row = (side) => (r) => {
      const on = s.side === side && s.sel.includes(r.n), st = side === 'pc' ? this.status(r) : s.edit === r.n ? 'Offen' : '';
      return { ...icon(r.k), name: r.n, size: r.s, date: r.d, on, cls: on ? 'on' : '', st, hasSt: !!st, noSt: !st, stCls: st === 'Neu' ? 'st new' : st === 'Geändert' ? 'st chg' : 'st edi',
        pick: () => this.setState((t) => ({ side, sel: t.side !== side ? [r.n] : on ? t.sel.filter((n) => n !== r.n) : [...t.sel, r.n] })) };
    };
    const opts = (k, xs) => xs.map(([id, label]) => ({ label, on: s[k] === id, cls: s[k] === id ? 'seg on' : 'seg', pick: set({ [k]: id, ...(k === 'proto' ? { auth: 'pw' } : {}) }) }));
    const n = s.sel.length, act = s.q.filter((x) => !x.done), open = this.pending(), cur = s.servers.find((v) => v.n === s.cur) || s.servers[0], d = s.dlg || {}, files = s.view === 'files', key = s.view === 'key';
    const one = n === 1 ? s[s.side].find((r) => r.n === s.sel[0]) : null, idle = n === 0;
    const server = (v) => ({ name: v.n, addr: v.addr, how: v.how, last: v.last, letter: v.n[0].toUpperCase(), av: 'av ' + v.c, live: v.state === 'on', howCls: v.plain ? 'bad' : 'mu', now: v.n === s.cur && (files || key), cls: v.n === s.cur && (files || key) ? 'side now' : 'side', go: () => this.connect(v.n) });
    const count = (list, a, b) => (list.length === 1 ? '1 ' + a : list.length + ' ' + b);
    return {
      root: ['app', 't-' + s.theme, 'a-' + s.accent, 'r-' + s.row, 'f-' + s.font, 'p-' + s.panes, 'dk-' + s.dock].join(' '),
      servers: s.servers.map(server), side: s.servers.slice(0, 5).map(server), curName: cur.n, curAddr: cur.addr, curPlain: !!cur.plain, curSafe: !cur.plain,
      isFiles: files, isServers: s.view === 'servers', isSettings: s.view === 'settings', isNew: key && cur.state !== 'changed', isChanged: key && cur.state === 'changed',
      goServers: set({ view: 'servers' }), goSettings: set({ view: 'settings' }), srvCls: s.view === 'servers' ? 'side now' : 'side', setCls: s.view === 'settings' ? 'side now' : 'side',
      pc: s.pc.map(row('pc')), srv: s.srv.map(row('srv')), two: s.panes === 'two',
      hasSel: n > 0, selPc: n > 0 && s.side === 'pc', selSrv: n > 0 && s.side === 'srv', selText: n === 1 ? s.sel[0] : n + ' ausgewählt', one: n === 1, editable: !!one && s.side === 'srv' && one.k !== 'dir' && one.k !== 'img' && one.n !== s.edit,
      changes: idle && !s.edit && open.length > 0 && s.panes === 'two', busy: idle && !s.edit && !open.length && act.length > 0, synced: idle && !s.edit && s.panes === 'two' && !open.length && !act.length, editing: idle && !!s.edit, editName: s.edit,
      showBar: !idle || !!s.edit || s.panes === 'two' || act.length > 0,
      changeText: count(open, 'Datei ist neu oder geändert', 'Dateien sind neu oder geändert'), sendAll: () => this.send(open, true), sendSel: () => this.send(s.sel, true), getSel: () => this.fetchSel(), clear: set({ sel: [] }),
      startEdit: set({ edit: s.sel[0], sel: [] }), stopEdit: set({ edit: '' }),
      askDel: () => this.ask({ kind: 'del', title: n === 1 ? s.sel[0] + ' löschen?' : n + ' Einträge löschen?', body: s.side === 'srv' ? 'Auf dem Server gibt es keinen Papierkorb. Das lässt sich nicht rückgängig machen.' : 'Sluice verschiebt die Auswahl in den Windows-Papierkorb.', ok: s.side === 'srv' ? 'Endgültig löschen' : 'In den Papierkorb' }),
      askRen: () => this.ask({ kind: 'ren', title: 'Umbenennen', text: s.sel[0], ok: 'Umbenennen' }), askImp: () => this.ask({ kind: 'imp', title: 'Server aus FileZilla übernehmen', ok: 'Übernehmen' }),
      dlgOn: !!s.dlg, dlgTitle: d.title || '', dlgBody: d.body || '', hasBody: !!d.body, dlgOk: d.kind === 'imp' ? count(s.take, 'Server übernehmen', 'Server übernehmen') : d.ok || '', okCls: d.kind === 'del' || d.kind === 'over' ? 'btn danger' : 'btn pri', okOff: d.kind === 'imp' && !s.take.length, isRen: d.kind === 'ren', isImp: d.kind === 'imp', dlgErr: d.err || '', hasDlgErr: !!d.err,
      no: set({ dlg: null }), yes: () => this.confirm(), text: s.text, onText: (e) => this.setState({ text: e.target.value }),
      found: FOUND.map((f) => { const on = s.take.includes(f.n); return { name: f.n, addr: f.addr, how: f.how, on, box: on ? 'box on' : 'box', tick: on ? 'M3.5 8.500l3 3 6-7' : '', flip: () => this.setState({ take: on ? s.take.filter((x) => x !== f.n) : [...s.take, f.n] }) }; }), canImport: !s.imported,
      queue: s.q.map((x) => ({ ...icon(x.k), name: x.n, w: Math.max(0, x.p) + '%', info: x.done ? (x.up ? 'Hochgeladen' : 'Heruntergeladen') : x.p <= 0 ? 'Wartet' : x.p + ' % von ' + x.size, bar: x.done ? 'bar ok' : 'bar' })), showQueue: s.open && files, noQueue: !s.q.length, toggleQueue: set({ open: !s.open }), queueOpen: s.open,
      queueText: act.length ? count(act, 'Datei wird übertragen', 'Dateien werden übertragen') : s.q.length ? 'Alles übertragen' : 'Übertragungen',
      showTerm: s.term && files, term: s.term, termCls: s.term ? 'gh held' : 'gh', toggleTerm: set({ term: !s.term }),
      palOn: s.pal, openPal: () => this.openPal(), closePal: set({ pal: false }), find: s.find, onFind: (e) => this.setState({ find: e.target.value, at: 0 }), hits: this.hits().map((h, i) => ({ ...icon(h.k), name: h.n, where: h.w, go: h.go, cls: i === s.at ? 'hit now' : 'hit' })), noHits: s.pal && !this.hits().length,
      protos: opts('proto', [['SFTP', 'SFTP'], ['FTPS', 'FTPS'], ['FTP', 'FTP']]), auths: opts('auth', [['pw', 'Passwort'], ['key', 'Schlüsseldatei']]), isSftp: s.proto === 'SFTP', isPw: s.auth === 'pw', isKey: s.auth === 'key', isFtp: s.proto === 'FTP', port: PORT[s.proto],
      host: s.host, user: s.user, onHost: (e) => this.setState({ host: e.target.value, err: '' }), onUser: (e) => this.setState({ user: e.target.value }), err: s.err, hasErr: !!s.err, quick: () => this.quick(),
      trust: () => this.trust(), notChecked: !s.checked, checked: s.checked, chkBox: s.checked ? 'box on' : 'box', chkTick: s.checked ? 'M3.5 8.500l3 3 6-7' : '', flipCheck: set({ checked: !s.checked }),
      navs: opts('nav', [['look', 'Aussehen'], ['layout', 'Layout'], ['keys', 'Tastenkürzel']]), isLook: s.nav === 'look', isLayout: s.nav === 'layout', isKeys: s.nav === 'keys',
      themes: opts('theme', [['dark', 'Graphit'], ['auber', 'Aubergine'], ['light', 'Hell']]), accents: opts('accent', [['plain', 'Neutral'], ['blue', 'Blau'], ['peach', 'Pfirsich']]), rows: opts('row', [['tight', 'Kompakt'], ['normal', 'Normal'], ['airy', 'Luftig']]), fonts: opts('font', [['geist', 'Geist'], ['figtree', 'Figtree'], ['segoe', 'Segoe UI']]),
      panes: opts('panes', [['two', 'PC und Server'], ['one', 'Nur Server']]), docks: opts('dock', [['bottom', 'Unten'], ['right', 'Rechts']]), sample: s.pc.slice(2, 6).map(row('none')),
      keys: [['Suchen', 'Dateien, Server und Befehle', 'Strg K'], ['Hochladen', 'Auswahl auf diesem PC', 'Strg U'], ['Herunterladen', 'Auswahl auf dem Server', 'Strg D'], ['Bearbeiten', 'Öffnet die Datei in deinem Editor', 'F4'], ['Seite wechseln', 'Zwischen PC und Server', 'Tab'], ['Terminal', 'Ein- und ausblenden', 'Strg Ö']].map(([name, info, combo]) => ({ name, info, combo, aria: 'Tastenkürzel für ' + name + ' ändern, aktuell ' + combo })),
    };
  }
}
