#!/usr/bin/env node
// SPDX-License-Identifier: GPL-3.0-or-later
// Drives KOSurf on the Kobo through Chromium's remote debugging, reached
// over an SSH tunnel (ssh -L 9222:127.0.0.1:9222). Needs Node 22 or later.
//
//   kobo-devtools.mjs pages                 list open pages
//   kobo-devtools.mjs eval '<js>'           run JavaScript in the page
//   kobo-devtools.mjs open <url>            load a page
//   kobo-devtools.mjs shot <file.png>       save a screenshot of the page
//   kobo-devtools.mjs tap <x> <y>           tap at CSS pixels
//   kobo-devtools.mjs watch [seconds]       print console messages, errors
//                                           and failed requests, all frames

const base = process.env.KOBO_DEVTOOLS || 'http://127.0.0.1:9222';
const [cmd, ...args] = process.argv.slice(2);

async function pageTarget() {
  const list = await (await fetch(`${base}/json/list`)).json();
  const page = list.find((t) => t.type === 'page' && !t.url.startsWith('kosurf'))
            || list.find((t) => t.type === 'page');
  if (!page) throw new Error('no page open in KOSurf');
  return page;
}

function connect(url) {
  const ws = new WebSocket(url);
  let id = 0;
  const waiting = new Map();
  const listeners = [];
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && waiting.has(msg.id)) {
      const { ok, fail } = waiting.get(msg.id);
      waiting.delete(msg.id);
      msg.error ? fail(new Error(msg.error.message)) : ok(msg.result);
    } else {
      for (const l of listeners) l(msg);
    }
  };
  const send = (method, params = {}, sessionId) =>
    new Promise((ok, fail) => {
      waiting.set(++id, { ok, fail });
      ws.send(JSON.stringify({ id, method, params, sessionId }));
    });
  return new Promise((ok, fail) => {
    ws.onopen = () => ok({ send, on: (l) => listeners.push(l), close: () => ws.close() });
    ws.onerror = () => fail(new Error(`cannot reach ${url}`));
  });
}

async function main() {
  if (cmd === 'pages') {
    const list = await (await fetch(`${base}/json/list`)).json();
    for (const t of list) console.log(`${t.type}\t${t.url}`);
    return;
  }
  const page = await pageTarget();
  const cdp = await connect(page.webSocketDebuggerUrl);
  try {
    if (cmd === 'eval') {
      const r = await cdp.send('Runtime.evaluate', {
        expression: args.join(' '), returnByValue: true, awaitPromise: true,
      });
      console.log(r.exceptionDetails ? `error: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`
                                     : JSON.stringify(r.result.value, null, 2));
    } else if (cmd === 'open') {
      await cdp.send('Page.navigate', { url: args[0] });
      console.log(`opened ${args[0]}`);
    } else if (cmd === 'shot') {
      const r = await cdp.send('Page.captureScreenshot', { format: 'png' });
      (await import('node:fs')).writeFileSync(args[0], Buffer.from(r.data, 'base64'));
      console.log(`saved ${args[0]}`);
    } else if (cmd === 'tap') {
      const [x, y] = args.map(Number);
      for (const type of ['mousePressed', 'mouseReleased'])
        await cdp.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
      console.log(`tapped ${x},${y}`);
    } else if (cmd === 'watch') {
      // Attach to every frame, cross-site ones too (Cloudflare's check runs
      // in its own frame), and print what each one reports.
      const seconds = Number(args[0] || 60);
      const browser = await connect((await (await fetch(`${base}/json/version`)).json()).webSocketDebuggerUrl);
      const urls = new Map();
      const host = (u) => { try { return new URL(u).host || u; } catch { return u || '?'; } };
      const watchSession = async (sessionId) => {
        for (const d of ['Runtime', 'Log', 'Network'])
          await browser.send(`${d}.enable`, {}, sessionId).catch(() => {});
        await browser.send('Target.setAutoAttach',
          { autoAttach: true, waitForDebuggerOnStart: false, flatten: true }, sessionId).catch(() => {});
        await browser.send('Runtime.runIfWaitingForDebugger', {}, sessionId).catch(() => {});
      };
      browser.on(async (m) => {
        const p = m.params || {};
        const where = urls.get(m.sessionId) || '';
        if (m.method === 'Target.attachedToTarget') {
          urls.set(p.sessionId, host(p.targetInfo.url));
          console.log(`[attach] ${p.targetInfo.type} ${p.targetInfo.url.slice(0, 120)}`);
          await watchSession(p.sessionId);
        } else if (m.method === 'Runtime.consoleAPICalled') {
          console.log(`[${where}] console.${p.type}: ${p.args.map((a) => a.value ?? a.description ?? a.type).join(' ').slice(0, 400)}`);
        } else if (m.method === 'Runtime.exceptionThrown') {
          const e = p.exceptionDetails;
          console.log(`[${where}] exception: ${(e.exception?.description ?? e.text).slice(0, 400)}`);
        } else if (m.method === 'Log.entryAdded') {
          console.log(`[${where}] log ${p.entry.level}: ${p.entry.text.slice(0, 400)}`);
        } else if (m.method === 'Network.responseReceived' && p.response.status >= 400) {
          console.log(`[${where}] HTTP ${p.response.status} ${p.response.url.slice(0, 160)}`);
        } else if (m.method === 'Network.loadingFailed' && !p.canceled) {
          console.log(`[${where}] failed ${p.errorText} ${p.blockedReason ?? ''}`);
        }
      });
      const { sessionId } = await browser.send('Target.attachToTarget', { targetId: page.id, flatten: true });
      urls.set(sessionId, host(page.url));
      await watchSession(sessionId);
      console.log(`watching ${page.url} for ${seconds}s`);
      await new Promise((r) => setTimeout(r, seconds * 1000));
      browser.close();
    } else {
      console.log('commands: pages, eval, open, shot, tap, watch');
    }
  } finally {
    cdp.close();
  }
}

main().catch((e) => { console.error(e.message); process.exit(1); });
