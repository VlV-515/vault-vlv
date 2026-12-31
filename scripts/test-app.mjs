// Tests the real app: its window, the Rust side and the sealed vault. Everything lives
// in a temporary folder, so the real vault is never opened, and the clipboard is a private one.
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, existsSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { connect } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const dir = mkdtempSync(join(tmpdir(), 'vault-app-'));
const processes = [];
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const answers = (port) =>
  new Promise((resolve) => {
    const socket = connect(port, '127.0.0.1', () => (socket.destroy(), resolve(true)));
    socket.on('error', () => resolve(false));
  });

const CSV = `url,username,password,totp,extra,name,grouping,fav
https://shop.example.com,ana@example.com,"Marea,Cobre",,first line,Shop,Bought\\Online,1
https://shop.example.com,ana@example.com,"Marea,Cobre",,first line,Shop,Bought\\Online,1
http://sn,,,,"NoteType:Credit Card
Number:0000 1234
Notes:Fictional",Green card,,0
http://sn,,,,green card number is in the drawer,Green card,,0
`;
let failed = 0;
async function run(name, parts) {
  const data = join(dir, name);
  const files = `${data}-files`;
  mkdirSync(files);
  mkdirSync(data);
  // Without this it takes the language of the Mac.
  writeFileSync(join(data, 'settings.json'), '{"language":"en","theme":"dark","welcomed":true}');
  writeFileSync(join(files, 'import.csv'), CSV);
  writeFileSync(join(files, 'attach.txt'), 'Fictional text');
  for (const part of parts) {
    if (part === 4) writeFileSync(join(data, 'vault.json'), 'nothing');
    const made = readdirSync(files).find((file) => file.endsWith('.vaultvlv'));
    if (made) renameSync(join(files, made), join(files, 'restore.vaultvlv'));
    const script = `${data}.js`;
    writeFileSync(script, `{const PART = ${part};\n${readFileSync(join(root, 'tests/app.js'), 'utf8')}}`);
    const env = { ...process.env, VAULT_DATA_DIR: data, VAULT_DEMO: '1', VAULT_SCRIPT: script, VAULT_FILES: files };
    const app = spawn(join(root, 'src-tauri/target/debug/vault-vlv'), [], { env, stdio: ['ignore', 'pipe', 'inherit'] });
    processes.push(app);
    let output = '';
    // Quiet for this long, it is stuck.
    let last = Date.now();
    app.stdout.on('data', (text) => {
      process.stdout.write(text);
      output += text;
      last = Date.now();
    });
    const limit = setInterval(() => Date.now() - last > (part === 3 ? 90_000 : 15_000) && app.kill(), 500);
    await new Promise((resolve) => app.on('exit', resolve));
    clearInterval(limit);
    failed += output.match(/^✗/gm)?.length ?? 0;
    // Nothing of the vault can be read on the disk.
    for (const word of ['Luna', 'Marea', 'example.com', 'Shop', 'fictional vault', 'recovery-codes']) {
      if (existsSync(join(data, 'vault.json')) && readFileSync(join(data, 'vault.json')).includes(word)) {
        console.log(`✗ “${word}” is readable in the file`);
        failed++;
      }
    }
    if (!output.includes(`part ${part} ended`)) {
      console.log(`✗ part ${part} did not end`);
      failed++;
      break;
    }
  }
}
try {
  execFileSync('cargo', ['build', '--quiet'], { cwd: join(root, 'src-tauri'), stdio: 'inherit' });
  if (!(await answers(1480))) processes.push(spawn('npx', ['vite'], { cwd: root, stdio: 'ignore' }));
  for (let left = 100; !(await answers(1480)); left--) {
    if (!left) throw new Error('The interface did not start');
    await pause(100);
  }
  // The second part opens the vault of the first again. The third one waits a minute, so both run at once.
  // `--quick` leaves the minute out.
  await Promise.all([run('one', [1, 2, 4]), ...(process.argv.includes('--quick') ? [] : [run('two', [3])])]);
} finally {
  for (const child of processes) child.kill();
  rmSync(dir, { recursive: true, force: true });
}
console.log(failed ? `${failed} failed` : 'All passed');
process.exit(failed ? 1 : 0);
