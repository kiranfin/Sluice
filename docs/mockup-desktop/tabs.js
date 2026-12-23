// Tabs: one per session. Each keeps its server, folders, selection and terminal to itself.
const OWN = ['cur', 'live', 'side', 'sel', 'anchor', 'ren', 'edit', 'path', 'term'];
const newTab = (cur = '', more = {}) => ({ cur, live: false, side: 'pc', sel: [], anchor: '', ren: null, edit: '', path: { ...ROOT }, term: [], ...more });
const TABS = [
  newTab('web-01', { live: true, term: [['nginx -t', 'nginx: configuration file /etc/nginx/nginx.conf test is successful']] }),
  newTab('staging', { live: true, path: { pc: ROOT.pc + '\\assets', srv: ROOT.srv + '/assets' }, term: [['uptime', '18:55:02 up 41 days, 2 users, load average: 0.08']] }),
];
let tabAt = 0;
// The rest of the mockup reads and writes S.cur, S.path and so on and always means the front tab.
OWN.forEach((key) => Object.defineProperty(S, key, { get: () => TABS[tabAt][key], set: (v) => { TABS[tabAt][key] = v; } }));

const serverOf = (tab) => SERVERS.find((s) => s.n === tab.cur);
const running = (tab) => active().filter((x) => x.server === serverOf(tab)).length;
const tabName = (tab) => tab.cur || 'Neuer Tab';
/** Two tabs of the same server are told apart by a number. */
function tabNumber(tab) {
  const nth = tab.cur ? TABS.filter((t) => t.cur === tab.cur).indexOf(tab) : 0;
  return nth ? `(${nth + 1})` : '';
}

/** Finishes what is being typed. False if that raised a question. */
function settle() {
  if (S.ren) endRename(true);
  return !DLG;
}
function showTab(i) {
  if (i === tabAt || !settle()) return;
  tabAt = i;
  draw();
}
function addTab(tab = newTab()) {
  if (!settle()) return;
  TABS.splice(tabAt + 1, 0, tab);
  tabAt++;
  draw();
}
const copyTab = (i) => { showTab(i); addTab(newTab(S.cur, { live: S.live, path: { ...S.path } })); };

function dropTab(tab) {
  const i = TABS.indexOf(tab);
  TABS.splice(i, 1);
  if (!TABS.length) TABS.push(newTab());
  if (i < tabAt || tabAt === TABS.length) tabAt = Math.max(0, tabAt - 1);
  draw();
}
function closeTab(i) {
  if (!settle()) return;
  const tab = TABS[i], server = serverOf(tab), n = running(tab), last = TABS.filter((t) => t.cur === tab.cur).length === 1;
  if (!last || !(n || tab.edit)) return dropTab(tab);
  const text = n ? `${many(n, 'Übertragung läuft', 'Übertragungen laufen')} noch. Beim Schließen bricht Sluice sie ab.` : `${tab.edit} ist noch im Editor offen. Nach dem Schließen lädt Sluice die Datei beim Speichern nicht mehr hoch.`;
  confirmBox(`${tab.cur} schließen?`, text, 'Tab schließen', () => {
    active().filter((x) => x.server === server).forEach((x) => { x.state = 'stop'; });
    dropTab(tab);
  });
}

function drawTabs() {
  const focused = document.activeElement?.closest?.('#tabs') && document.activeElement.dataset.show !== undefined;
  $('tabs').innerHTML = TABS.map((tab, i) => {
    const s = serverOf(tab), n = running(tab), name = esc(tabName(tab)), nth = tabNumber(tab);
    const state = !s ? 'Noch kein Server gewählt' : `${s.user}@${s.host}, ${tab.live ? `verbunden, ${tab.path.srv}` : 'nicht verbunden'}${n ? `, ${many(n, 'Übertragung läuft', 'Übertragungen laufen')}` : ''}`;
    const sign = n ? icon('upload', 'busy') : s ? `<i class="dot ${tab.live ? '' : 'off'}"></i>` : '';
    return `<div class="stab ${i === tabAt ? 'now' : ''}" data-tabmenu="${i}" title="${esc(state)}"><button role="tab" aria-selected="${i === tabAt}" tabindex="${i === tabAt ? 0 : -1}" aria-label="${name}, ${esc(state)}" data-show="${i}">${sign}<span class="cut">${name}</span>${nth ? `<small>${nth}</small>` : ''}</button><button class="shut" data-shut="${i}" tabindex="-1" aria-label="${name} schließen" title="Tab schließen (Strg+W)">${icon('close')}</button></div>`;
  }).join('');
  const now = $('tabs').children[tabAt];
  now.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  if (focused) now.firstChild.focus();
}

/** Opens a server: in its own tab if there is one, in this one if it is free, else in a new one. */
function connect(n, extra = false) {
  if (!settle()) hide();
  const s = SERVERS.find((x) => x.n === n), open = TABS.findIndex((t) => t.cur === n);
  hide();
  if (!extra && open >= 0) tabAt = TABS[tabAt].cur === n ? tabAt : open;
  else if (extra || S.live) addTab(newTab(n));
  if (S.cur !== n) Object.assign(S, newTab(n));
  if (S.live) return draw();
  Object.assign(S, { live: s.key === 'known', sel: [] });
  draw();
  if (!S.live) askKey(s);
}

const tabMenu = (i) => [
  { label: 'Tab duplizieren', can: () => !!TABS[i].cur, run: () => copyTab(i) },
  { label: 'Verbindung trennen', can: () => TABS[i].live, run: () => { showTab(i); CMD.disconnect.run(); } },
  '-',
  { label: 'Tab schließen', key: 'Strg+W', run: () => closeTab(i) },
];
const serverMenu = (n) => [
  { label: 'Verbinden', run: () => connect(n) },
  { label: 'In neuem Tab verbinden', run: () => connect(n, true) },
  '-',
  { label: 'Server bearbeiten', run: () => manager(n) },
];

$('tabs').addEventListener('wheel', (e) => { $('tabs').scrollLeft += e.deltaY; }, { passive: true });
$('tabs').addEventListener('auxclick', (e) => { const i = near(e, 'tabmenu'); if (e.button === 1 && i !== undefined) closeTab(+i); });
$('tabs').addEventListener('keydown', (e) => {
  const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  if (step) showTab((tabAt + step + TABS.length) % TABS.length);
  else if (e.key === 'Delete') closeTab(tabAt);
  else return;
  e.preventDefault();
  e.stopPropagation();
});
