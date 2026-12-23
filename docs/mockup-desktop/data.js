// Sample data of the mockup. Nothing here is real.
const ICON = {
  server: 'M2.5 3h11v4h-11zM2.5 9h11v4h-11zM5 5h.01M5 11h.01',
  pc: 'M2 3h12v8H2zM6 13.500h4M8 11v2.500',
  up: 'M8 13V3.500M4 7l4-4 4 4',
  upload: 'M8 10.500V2.500M4.800 5.500L8 2.300l3.200 3.200M2.500 10v3.500h11V10',
  download: 'M8 2.500v8M4.800 7.500L8 10.700l3.200-3.200M2.500 10v3.500h11V10',
  all: 'M5 13V4M2.300 6.500L5 3.800l2.700 2.700M11 13V4M8.300 6.500L11 3.800l2.700 2.700',
  edit: 'M3 13l.7-3L11 2.700l2.300 2.300L6 12.300zM9.500 4.200l2.300 2.300',
  rename: 'M9 4.500H2v7h7M12 4.500h2v7h-2M10.500 2.500v11M9.300 2.500h2.400M9.300 13.500h2.400',
  trash: 'M3 4.500h10M6.300 4.500v-2h3.400v2M4.200 4.500l.6 9h6.400l.6-9M6.700 7v4M9.300 7v4',
  folder: 'M2 12.500v-9h4l1.500 1.700H14v7.300zM8 7.200v3.600M6.200 9h3.600',
  refresh: 'M13 8a5 5 0 1 1-1.500-3.600M13 2.300v2.600h-2.600',
  find: 'M7 11.500a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9zM10.300 10.300l3.400 3.400',
  term: 'M2 3h12v10H2zM4.500 6l2 2-2 2M8.500 10h3',
  plus: 'M8 3.500v9M3.500 8h9', close: 'M4 4l8 8M12 4l-8 8', check: 'M3.500 8.500l3 3 6-7', radio: 'M7 8a1 1 0 1 0 2 0 1 1 0 1 0-2 0',
  asc: 'M4 10l4-4 4 4', desc: 'M4 6l4 4 4-4', right: 'M3 8h10M9.500 4.500L13 8l-3.500 3.500',
  ask: 'M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12zM6.300 6.300c.2-2 3.500-1.800 3.400.1 0 1.200-1.700 1.300-1.700 2.500M8 11h.01',
  warn: 'M8 2.500l6 11H2zM8 6.500v3.500M8 12h.01',
  dir: 'M1.500 4c0-.6.4-1 1-1h3.300l1.500 1.500h6.200c.6 0 1 .4 1 1V12c0 .6-.4 1-1 1h-11c-.6 0-1-.4-1-1z',
  code: 'M3.500 1.800h6l3 3v9.400h-9zM7 7L5.500 8.700 7 10.400M9 7l1.500 1.700L9 10.400',
  img: 'M2 3h12v10H2zM2 11l3.500-3.500 3 3L10.500 8.500 14 12M10.500 5.800h.01',
  txt: 'M3.500 1.800h6l3 3v9.400h-9zM5.700 7h4.600M5.700 9.200h4.600M5.700 11.400h2.800',
  cfg: 'M3.500 1.800h6l3 3v9.400h-9zM5.700 7.500h4.600M5.700 10.500h4.600M7 6.600v1.800M9 9.600v1.800',
};
const KB = 1024;
const dir = (n, d) => ({ n, k: 'dir', s: 0, d });
const file = (n, k, kb, d) => ({ n, k, s: Math.round(kb * KB), d });
const D = { now: '2026-12-23 18:55', noon: '2026-12-23 12:10', dec: '2026-12-18 14:05', early: '2026-12-02 09:31', nov: '2026-11-14 16:20' };
const shared = [file('404.html', 'code', 3.1, D.dec), file('favicon.svg', 'img', 1.2, D.nov), file('leistungen.html', 'code', 7.2, D.dec), file('robots.txt', 'txt', 0.09, D.nov), file('sitemap.xml', 'code', 2.7, D.dec)];
const assets = [file('app.js', 'code', 46.300, D.dec), file('logo.svg', 'img', 3.4, D.nov), file('team.jpg', 'img', 412, D.early)];
const fonts = [file('geist-400.woff2', 'txt', 28.100, D.early), file('geist-600.woff2', 'txt', 28.900, D.early)];
const ROOT = { pc: 'C:\\Projekte\\portfolio\\dist', srv: '/var/www/portfolio' };
const FILES = {
  pc: {
    'C:\\': [dir('Projekte', D.now), dir('Users', D.early), dir('Windows', D.dec)],
    'C:\\Projekte': [dir('kundenshop', D.early), dir('portfolio', D.now)],
    'C:\\Projekte\\portfolio': [dir('dist', D.now), dir('src', D.now), file('package.json', 'cfg', 1.1, D.dec)],
    [ROOT.pc]: [dir('assets', D.now), dir('entwurf', D.now), dir('fonts', D.early), ...shared, file('.env', 'cfg', 0.2, D.early), file('impressum.html', 'code', 2.2, D.now), file('index.html', 'code', 8.4, D.now), file('kontakt.html', 'code', 5.9, D.now), file('style.css', 'code', 4.0, D.dec), file('vorschau.jpg', 'img', 1843, D.now)],
    [ROOT.pc + '\\assets']: [...assets, file('hero.jpg', 'img', 638, D.now)],
    [ROOT.pc + '\\fonts']: fonts,
    [ROOT.pc + '\\entwurf']: [file('startseite.html', 'code', 6.3, D.now)],
  },
  start: {
    '/': [dir('etc', D.dec), dir('home', D.early), dir('var', D.dec)],
    '/var': [dir('log', D.now), dir('www', D.dec)],
    '/var/www': [dir('html', D.nov), dir('portfolio', D.dec)],
    [ROOT.srv]: [dir('assets', D.dec), dir('fonts', D.early), dir('logs', D.now), ...shared, file('.htaccess', 'cfg', 0.4, D.nov), file('index.html', 'code', 8.2, D.dec), file('kontakt.html', 'code', 5.7, D.dec), file('nginx.conf', 'cfg', 1.6, D.noon), file('style.css', 'code', 4.4, D.noon)],
    [ROOT.srv + '/assets']: assets,
    [ROOT.srv + '/fonts']: fonts,
    [ROOT.srv + '/logs']: [file('access.log', 'txt', 2210, D.now), file('error.log', 'txt', 14.2, D.noon)],
  },
};
const server = (n, proto, user, host, login, key) => ({ n, proto, user, host, port: { SFTP: 22, FTPS: 21, FTP: 21 }[proto], login, key, local: ROOT.pc, remote: ROOT.srv, skip: '.git, node_modules, .env*' });
const SERVERS = [server('web-01', 'SFTP', 'deploy', 'web-01.example.net', 'key', 'known'), server('staging', 'SFTP', 'stage', 'staging.example.net', 'pw', 'known'), server('testserver', 'SFTP', 'test', 'test.example.net', 'pw', 'new'), server('nas-keller', 'SFTP', 'admin', '192.168.178.20', 'pw', 'changed'), server('drucker', 'FTP', 'scan', '192.168.178.31', 'pw', 'known')];
/** Every server has its own files, copied from the start set on first use. */
const DISKS = new Map();
function disk(s) {
  if (!DISKS.has(s)) DISKS.set(s, structuredClone(FILES.start));
  return DISKS.get(s);
}
const FOUND = [server('shop-live', 'SFTP', 'shop', 'shop.example.net', 'pw', 'new'), server('blog', 'FTPS', 'blog', 'blog.example.net', 'pw', 'new'), server('backup', 'SFTP', 'backup', 'backup.example.net', 'key', 'new')];
const PRINT = ['SHA256:h7KcW2xPq9BtZ4nVrE1sLmD8yGfUo5JaTi3NbXw6RvQ', 'SHA256:4mQz9vT1kXe7Rb2LwYpN8sHc5uJdA0fGiO3tKqWxE6M', 'SHA256:pV8nC3yLr0ZsD6gKf2MaUe9TjBh7QxWi1oRt5NcSuE4'];
