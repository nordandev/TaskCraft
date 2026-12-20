// Made by Nordan
import {execFileSync} from 'node:child_process';
import {dirname, join} from 'node:path';
import {readdirSync, readFileSync, writeFileSync} from 'node:fs';

const crates = new Map();
for (const target of ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']) {
  const {packages, resolve} = JSON.parse(execFileSync('cargo', [
    'metadata', '--locked', '--format-version', '1', '--filter-platform', target,
  ], {maxBuffer: 32 * 1024 * 1024}));
  const nodes = new Map(resolve.nodes.map(node => [node.id, node]));
  const linked = new Set([resolve.root]);
  for (const id of linked) {
    for (const dep of nodes.get(id).deps) {
      if (dep.dep_kinds.some(k => k.kind === null)) linked.add(dep.pkg);
    }
  }
  for (const pkg of packages) {
    if (pkg.source && linked.has(pkg.id)) crates.set(pkg.id, pkg);
  }
}

const texts = new Map();
function include(label, path) {
  const text = readFileSync(path, 'utf8').replaceAll('\r\n', '\n').trim();
  if (!text) throw new Error('Empty license file ' + path);
  if (!texts.has(text)) texts.set(text, []);
  texts.get(text).push(label);
}
const out = ['<!-- Made by Nordan -->', '# Third-party notices', '',
  '## Rust dependencies', '', '| Crate | Version | License |', '| --- | --- | --- |'];
const packages = [...crates.values()].sort((a,b) => a.id.localeCompare(b.id, 'en'));
const iced = packages.find(p => p.name === 'iced');
for (const pkg of packages) {
  const dir = dirname(pkg.manifest_path);
  const files = readdirSync(dir, {withFileTypes: true})
    .filter(f => f.isFile() && /^(LICENSE|COPYING|NOTICE)/i.test(f.name))
    .map(f => join(dir, f.name)).sort();
  if (!files.length && pkg.name.startsWith('iced_')) {
    files.push(join(dirname(iced.manifest_path), 'LICENSE'));
  }
  if (!files.length && pkg.license === 'BSL-1.0') {
    files.push(join(dirname(packages.find(p => p.name === 'error-code').manifest_path), 'LICENSE'));
  }
  if (!files.length && pkg.license?.includes('Apache-2.0')) {
    files.push(join(dirname(packages.find(p => p.name === 'cfg-if').manifest_path), 'LICENSE-APACHE'));
  }
  if (!files.length && pkg.license !== 'CC0-1.0') throw new Error('Missing license for ' + pkg.id);
  for (const file of files) include(pkg.name + ' ' + pkg.version, file);
  if (pkg.name === 'libdbus-sys') {
    include('D-Bus (Linux)', join(dir, 'vendor', 'dbus', 'COPYING'));
  }
  out.push('| ' + [pkg.name, pkg.version, pkg.license || pkg.license_file].join(' | ') + ' |');
}
include('JetBrains Mono', 'assets/fonts/JetBrainsMono-OFL.txt');
include('Nerd Fonts', 'assets/fonts/NerdFonts-LICENSE.txt');
include('WiX Toolset', 'packaging/windows/WIX-LICENSE.txt');
include('AppImage runtime', 'packaging/AppImage-LICENSE.txt');
out.push('', '## License texts', '');
for (const [text, names] of texts) {
  out.push('### ' + names.join(', '), '', '~~~~', text, '~~~~', '');
}
writeFileSync(process.argv[2], out.join('\n'));
