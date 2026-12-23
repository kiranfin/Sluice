// State and small helpers shared by all parts.
const $ = (id) => document.getElementById(id);
const esc = (t) => String(t).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const icon = (n, cls = '') => `<svg class="i ${cls}" viewBox="0 0 16 16" aria-hidden="true"><path d="${ICON[n]}"/></svg>`;
const nr = (x, digits = 0) => x.toLocaleString('de-DE', { maximumFractionDigits: digits });
const size = (b) => (b >= KB * KB ? nr(b / KB / KB, 1) + ' MB' : b >= KB ? nr(b / KB, 1) + ' KB' : b + ' B');
const when = (d) => d.replace(/(\d+)-(\d+)-(\d+)/, '$3.$2.$1');
const many = (n, one, more) => (n === 1 ? '1 ' + one : nr(n) + ' ' + more);

const S = {
  sort: { pc: ['n', 1], srv: ['n', 1] },
  hidden: false, sidebar: true, dock: true, tab: 'queue', panes: 'two', theme: 'dark', accent: 'theme', font: 'geist', row: 'tight',
  q: [
    { server: SERVERS[0], n: 'robots.txt', up: true, s: 92, p: 100, state: 'done', to: '/var/www/portfolio' },
    { server: SERVERS[0], n: 'nginx.conf', up: false, s: 1638, p: 100, state: 'done', to: 'C:\\Projekte\\portfolio' },
  ],
};
const current = () => SERVERS.find((s) => s.n === S.cur) || SERVERS[0];
Object.defineProperty(FILES, 'srv', { get: () => disk(current()) });
const zoom = () => Math.min(1, Math.max(0.6, innerWidth / 1000));

// Menus: an entry is a command id, '-' for a line, or { head } or { label, on, run }.
let menuItems = [], menuFrom = null;
function openMenu(entries, x, y, from = null) {
  menuItems = entries;
  menuFrom = from;
  const line = (e, i) => {
    if (e === '-') return '<hr>';
    if (e.head) return `<small>${e.head}</small>`;
    const c = typeof e === 'string' ? CMD[e] : e, off = c.can && !c.can();
    const mark = c.on ? (c.on() ? icon(c.radio ? 'radio' : 'check') : '<span class="i"></span>') : c.icon ? icon(c.icon) : '<span class="i"></span>';
    return `<button class="item" role="menuitem" data-menu="${i}" ${off ? 'disabled' : ''}>${mark}<span>${esc(typeof c.label === 'function' ? c.label() : c.label)}</span>${c.key ? `<kbd>${c.key}</kbd>` : ''}</button>`;
  };
  $('layer').innerHTML = `<div class="menu" role="menu">${entries.map(line).join('')}</div>`;
  const box = $('layer').firstChild, z = zoom();
  box.style.left = Math.max(4, Math.min(x / z, innerWidth / z - box.offsetWidth - 6)) + 'px';
  box.style.top = Math.max(4, Math.min(y / z, innerHeight / z - box.offsetHeight - 6)) + 'px';
  drawMenubar();
}
function closeMenu() {
  if (!$('layer').firstChild) return;
  $('layer').innerHTML = '';
  menuFrom = null;
  drawMenubar();
}
function openTop(i) {
  const r = $('menubar').children[i].getBoundingClientRect();
  openMenu(MENUS[i][1](), r.left, r.bottom + 1, i);
}
function moveInMenu(step) {
  const all = [...$('layer').querySelectorAll('.item:enabled')];
  const at = all.indexOf(document.activeElement);
  all[(at + step + all.length + (at < 0 && step < 0 ? 1 : 0)) % all.length]?.focus();
}

// Every divider and column edge is dragged the same way.
function dragSize(e, apply) {
  e.preventDefault();
  const move = (m) => apply(m.clientX / zoom(), m.clientY / zoom());
  const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); };
  addEventListener('pointermove', move);
  addEventListener('pointerup', up);
}
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
