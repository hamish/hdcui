// Smoke test for the static web build: serves a directory, loads it in headless Chrome and
// checks that the WASM module starts (graphics initialised, placeholder removed, no errors).
// Usage: node scripts/web-smoke.mjs <dist-dir>
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFile, mkdtemp } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { extname, join, normalize } from 'node:path';

const root = normalize(process.argv[2] ?? 'dist');
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const server = createServer(async (req, res) => {
  try {
    const path = req.url === '/' ? '/index.html' : req.url.split('?')[0];
    const file = normalize(join(root, path));
    if (!file.startsWith(root)) throw new Error('outside root');
    const body = await readFile(file);
    res.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(0);
const port = server.address().port;

const debugPort = 9300 + Math.floor(Math.random() * 600); // avoid clashing with a stale Chrome
const chromeBin = process.env.CHROME_BIN ?? (process.platform === 'darwin'
  ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : 'google-chrome');
const chrome = spawn(chromeBin, [
  '--headless=new', '--no-sandbox', `--remote-debugging-port=${debugPort}`,
  '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
  '--window-size=900,600', `--user-data-dir=${await mkdtemp(join(tmpdir(), 'smoke-'))}`, 'about:blank',
], { stdio: 'ignore' });

const fail = (msg) => { console.error('FAIL: ' + msg); chrome.kill(); server.close(); process.exit(1); };

let page;
for (let i = 0; i < 60 && !page; i++) {
  try { page = (await (await fetch(`http://localhost:${debugPort}/json`)).json()).find((t) => t.type === 'page'); } catch {}
  await sleep(250);
}
if (!page) fail('Chrome did not start');

const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const pending = new Map();
const logs = [];
const errors = [];
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
  if (m.method === 'Runtime.consoleAPICalled') {
    const text = m.params.args.map((a) => a.value ?? a.description).join(' ');
    logs.push(text);
    if (m.params.type === 'error') errors.push(text);
  }
  if (m.method === 'Runtime.exceptionThrown') errors.push(`[t=${Math.round(performance.now())}ms started=${logs.some((l) => l.includes('initialized successfully'))}] ` + JSON.stringify(m.params.exceptionDetails).slice(0, 300));
};
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });

await send('Runtime.enable');
await send('Page.enable');
await send('Page.navigate', { url: `http://localhost:${port}/` });

let started = false;
for (let i = 0; i < 60 && !started; i++) {
  await sleep(500);
  started = logs.some((l) => l.includes('Browser graphics initialized successfully'));
}
await sleep(1000);
const status = await send('Runtime.evaluate', { expression: 'document.getElementById("status") === null' });
const placeholderGone = status.result?.result?.value === true;

console.log(logs.filter((l) => /graphics initialized/.test(l)).map((l) => l.slice(0, 120)).join('\n'));
chrome.kill();
server.close();
if (!started) fail('GPUI never reported graphics initialised');
if (!placeholderGone) fail('placeholder was not removed, so the app did not start');
if (errors.length) fail('console errors:\n' + errors.join('\n'));
console.log('web smoke test passed');
process.exit(0);
