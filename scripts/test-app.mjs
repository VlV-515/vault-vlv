// Tests the real app: its window, the Rust side and the file with the notes. Everything lives in
// a temporary folder, so the real vault are never opened.
import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { connect } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const dir = mkdtempSync(join(tmpdir(), 'notes-app-'));
const processes = [];
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const answers = (port) =>
  new Promise((resolve) => {
    const socket = connect(port, '127.0.0.1', () => (socket.destroy(), resolve(true)));
    socket.on('error', () => resolve(false));
  });

let failed = 0;
async function run(name, parts) {
  const data = join(dir, name);
  for (const part of parts) {
    const script = `${data}.js`;
    writeFileSync(script, `{const PART = ${part};\n${readFileSync(join(root, 'tests/app.js'), 'utf8')}}`);
    const env = { ...process.env, VAULT_DATA_DIR: data, VAULT_DEMO: '1', VAULT_SCRIPT: script, VAULT_FILE: `${data}.vaultvlv` };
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
    const limit = setInterval(() => Date.now() - last > 12_000 && app.kill(), 500);
    await new Promise((resolve) => app.on('exit', resolve));
    clearInterval(limit);
    failed += output.match(/^✗/gm)?.length ?? 0;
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
  // The second part opens the notes of the first again. The third one has its own, so both run at once.
  await Promise.all([run('one', [1, 2]), run('two', [3])]);
} finally {
  for (const child of processes) child.kill();
  rmSync(dir, { recursive: true, force: true });
}
console.log(failed ? `${failed} failed` : 'All passed');
process.exit(failed ? 1 : 0);
