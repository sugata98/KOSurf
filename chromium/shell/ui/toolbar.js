// kosurf toolbar. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// Sends commands to the shell through the document title
// ("kosurf:<n>:<command>[:<argument>]") and reads the shell's state from the
// URL fragment. See chromium/shell/toolbar.h.
'use strict';

let sequence = Date.now();
let state = {};

function send(command, argument) {
  sequence += 1;
  document.title = 'kosurf:' + sequence + ':' + command +
      (argument === undefined ? '' : ':' + argument);
}

// Where a page comes from, in words a reader recognises.
function where(url) {
  if (!url) return '';
  try {
    const u = new URL(url);
    if (u.protocol === 'file:') {
      const name = decodeURIComponent(u.pathname.split('/').pop() || '');
      return name.endsWith('library.html') ? 'Your saved pages' : 'Saved page · ' + name;
    }
    return u.host.replace(/^www\./, '');
  } catch (e) {
    return url;
  }
}

function render() {
  const p = new URLSearchParams(location.hash.slice(1));
  state = {
    title: p.get('title') || '',
    url: p.get('url') || '',
    back: p.get('back') === '1',
    forward: p.get('forward') === '1',
    loading: p.get('loading') === '1',
    menu: p.get('menu') === '1',
  };
  const shown = state.title || where(state.url) || 'kosurf';
  document.getElementById('title').textContent = shown;
  document.getElementById('where').textContent =
      state.loading ? 'Loading…' : where(state.url);
  document.getElementById('menu-title').textContent = shown;
  document.getElementById('menu-url').textContent = state.url;
  document.getElementById('back').disabled = !state.back;
  document.getElementById('forward').disabled = !state.forward;
  const reload = document.getElementById('reload');
  reload.textContent = state.loading ? 'Stop loading' : 'Reload page';
  reload.dataset.command = state.loading ? 'stop' : 'reload';
  document.body.classList.toggle('loading', state.loading);
  const opening = state.menu && !document.body.classList.contains('menu-open');
  document.body.classList.toggle('menu-open', state.menu);
  if (opening) {
    const address = document.getElementById('address');
    address.value = /^https?:/.test(state.url) ? state.url : '';
  }
}

document.getElementById('back').addEventListener('click', () => send('back'));
document.getElementById('forward').addEventListener('click', () => send('forward'));
document.getElementById('page').addEventListener('click', () => send('menu', state.menu ? 'close' : 'open'));
document.getElementById('more').addEventListener('click', () => send('menu', state.menu ? 'close' : 'open'));
for (const button of document.querySelectorAll('.menu [data-command]')) {
  button.addEventListener('click', () => send(button.dataset.command));
}

// What a person types: "example.com", "claude.ai/…" or a full address.
function toURL(text) {
  text = text.trim();
  if (!text) return '';
  if (/^[a-z][a-z0-9+.-]*:/i.test(text)) return text;
  return 'https://' + text;
}

document.getElementById('go').addEventListener('submit', (event) => {
  event.preventDefault();
  const url = toURL(document.getElementById('address').value);
  if (url) send('go', url);
});

window.addEventListener('hashchange', render);
render();
