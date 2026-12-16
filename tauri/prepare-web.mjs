// Copies the web app (the same files GitHub Pages serves) into ./www for Tauri,
// and loads tauri-bridge.js before the app's own script.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..');
const out = join(here, 'www');

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

for (const f of ['pdf-fonts.js', 'poster.jpg', 'icon.svg', 'icon-192.png', 'icon-512.png']) {
  if (existsSync(join(root, f))) cpSync(join(root, f), join(out, f));
}
if (existsSync(join(root, 'photos'))) cpSync(join(root, 'photos'), join(out, 'photos'), { recursive: true });
cpSync(join(here, 'tauri-bridge.js'), join(out, 'tauri-bridge.js'));

let html = readFileSync(join(root, 'index.html'), 'utf8');
const tag = '<script src="tauri-bridge.js"></script>';
html = html.includes('<head>') ? html.replace('<head>', '<head>\n' + tag) : tag + '\n' + html;
writeFileSync(join(out, 'index.html'), html);
console.log('www/ ready');
