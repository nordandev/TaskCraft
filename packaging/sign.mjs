// Made by Nordan
import { execFileSync } from 'node:child_process';
import { existsSync, lstatSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';

const gitGpg = join(process.env.ProgramFiles ?? 'C:/Program Files', 'Git', 'usr', 'bin', 'gpg.exe');
const gpg = process.platform === 'win32' && existsSync(gitGpg) ? gitGpg : 'gpg';
if (gpg === gitGpg) {
  // Git's keybox daemon needs its DLLs on PATH when started from PowerShell.
  process.env.PATH = dirname(gpg) + ';' + process.env.PATH;
}

function run(args, { input, cwd, stdin = 'pipe' } = {}) {
  return execFileSync(gpg, ['--no-options', '--batch', ...args], {
    cwd, input, stdio: [stdin, 'pipe', 'inherit'],
  });
}

function sign(file) {
  if (!lstatSync(file).isFile()) throw new Error('Choose a regular file.');
  const output = file + '.asc';
  if (existsSync(output)) throw new Error('Signature already exists at ' + output);

  const key = readFileSync(new URL('./taskcraft-release-key.asc', import.meta.url));
  const rows = run(['--with-colons', '--show-keys'], { input: key }).toString().split('\n');
  const id = rows.find(row => row.startsWith('fpr:'))?.split(':')[9];
  if (rows.filter(row => row.startsWith('pub:')).length !== 1 || !/^[0-9A-F]{40}$/.test(id)) {
    throw new Error('Expected one TaskCraft public key with a full fingerprint.');
  }

  // Git for Windows uses MSYS paths. Pass only a relative filename to GnuPG.
  const cwd = dirname(file);
  const name = './' + basename(file);
  const options = process.env.TASKCRAFT_SIGN_STDIN === '1' ? ['--pinentry-mode', 'loopback', '--passphrase-fd', '0'] : [];
  if (options.length && process.stdin.isTTY) throw new Error('Use the GnuPG prompt for interactive signing.');
  const signature = run([...options, '--local-user', id, '--armor', '--output', '-', '--detach-sign', name],
    { cwd, stdin: 'inherit' });
  run(['--assert-signer', id, '--verify', '-', name], { cwd, input: signature });
  writeFileSync(output, signature, { flag: 'wx' });
  console.log('Verified and saved ' + output);
}

try {
  if (process.argv.length !== 3) throw new Error('Usage: node packaging/sign.mjs <file>');
  sign(resolve(process.argv[2]));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
