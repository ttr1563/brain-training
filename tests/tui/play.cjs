'use strict';
const assert = require('node:assert/strict');
const { mkdtempSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { join, resolve } = require('node:path');
const { setTimeout: pause } = require('node:timers/promises');
const { Terminal } = require('@xterm/headless');
const pty = require('node-pty');

const executable = resolve(process.argv[2]);
const home = mkdtempSync(join(tmpdir(), 'noutore-'));
const size = { cols: 90, rows: 30 };

async function session(args, play) {
  const screen = new Terminal({ ...size, allowProposedApi: true });
  const app = pty.spawn(executable, args, {
    ...size, cwd: home, name: 'xterm-256color',
    env: { ...process.env, HOME: home, LOCALAPPDATA: home },
  });
  let exit;
  app.onExit(event => { exit = event; });
  app.onData(data => screen.write(data));
  screen.onData(data => app.write(data));

  async function expect(pattern) {
    const until = Date.now() + 10000;
    let text;
    do {
      await pause(30);
      const buffer = screen.buffer.active;
      text = Array.from({ length: size.rows }, (_, y) =>
        buffer.getLine(buffer.viewportY + y).translateToString(true)).join('\n');
      const match = text.replace(/\s/g, '').match(pattern);
      if (match) return match;
    } while (!exit && Date.now() < until);
    throw Error('Missing ' + pattern + '\n' + text);
  }

  try {
    await play(expect, keys => app.write(keys));
    for (let i = 0; !exit && i < 100; i++) await pause(50);
    assert.equal(exit?.exitCode, 0, 'expected a clean exit');
  } finally {
    if (!exit) app.kill();
    screen.dispose();
  }
}

async function test() {
  await session([], async (expect, send) => {
    await expect(/▶60s/);
    send('\x1b[B');
    await expect(/▶3m/);
    send('\x1b[B');
    await expect(/▶e計算\/無制限/);
    send('\r');
    const [, left, op, right] = await expect(/(\d+)([+−×÷])(\d+)=\?/);
    const a = Number(left), b = Number(right);
    const answer = { '+': a+b, '−': a-b, '×': a*b, '÷': a/b }[op];
    send(String(answer) + '\r');
    await expect(/GOOD/);
    send('0\r');
    await expect(/MISS/);
    send('\x1b');
    await expect(/2問中1問正解正答率50%/);
    send('\r');
  });
  console.log('PASS menu, endless, correct, incorrect, Esc and score');

  await session(['calc', '--time', '5'], async (expect, send) => {
    await expect(/00:0[45]/);
    send('m');
    await expect(/演出オン/);
    send('m');
    await expect(/演出オフ/);
    send('0\r');
    await expect(/2問目/);
    await expect(/時間終了1問中0問正解/);
    send('\r');
  });
  console.log('PASS effects, timer and timeout score');

  await session(['stats'], async (expect, send) => {
    await expect(/累計3問/);
    await expect(/四則演算3問33%/);
    send('\x1b');
  });
  console.log('PASS persisted score after restart');
}

test()
  .finally(() => rmSync(home, { recursive: true, force: true, maxRetries: 3 }))
  .then(() => {
    // ConPTY workers can keep Node alive after all child processes have exited.
    if (process.platform === 'win32') process.exit(0);
  });
