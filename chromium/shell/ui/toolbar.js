// KOSurf toolbar. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// Sends commands to the shell with kosurfSend (bridge.js) and reads the
// shell's state from the URL fragment. See chromium/shell/toolbar.h.
'use strict';

const send = window.kosurfSend;
let state = {};
let editOnOpen = false;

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
    picker: p.get('picker') === '1',
    orientation: p.get('orientation') || 'auto',
    article: p.get('article') || 'na',
  };
  const saved = p.get('saved');
  const bookmark = document.getElementById('bookmark');
  document.getElementById('bookmark-row').hidden = !saved || saved === 'na';
  bookmark.querySelector('span').textContent = saved === 'yes' ? 'Remove bookmark' : 'Add bookmark';
  bookmark.querySelector('svg').style.fill = saved === 'yes' ? 'currentColor' : 'none';
  const shown = state.title || where(state.url) || 'KOSurf';
  let primary = shown;
  let path = '';
  try {
    const u = new URL(state.url);
    if (u.protocol === 'https:' || u.protocol === 'http:') {
      primary = (u.protocol === 'http:' ? 'http://' : '') + u.host;
      path = u.pathname === '/' && !u.search ? '' : u.pathname + u.search;
    } else if (u.protocol === 'file:' && !state.title) {
      primary = decodeURIComponent(u.pathname.split('/').pop()) || 'Library';
    }
  } catch { /* Keep the title while navigating. */ }
  document.getElementById('where').textContent = primary;
  document.getElementById('path').textContent = path;
  document.getElementById('page').setAttribute('aria-label', 'Edit address, ' + primary + path);
  document.getElementById('more').setAttribute('aria-expanded', String(state.menu && !state.picker));
  document.getElementById('refresh').setAttribute('aria-label', state.loading ? 'Stop loading' : 'Reload page');
  document.getElementById('menu-title').textContent = shown;
  document.getElementById('back').disabled = !state.back;
  document.getElementById('forward').disabled = !state.forward;
  const reload = document.getElementById('reload');
  reload.querySelector('span').textContent = state.loading ? 'Stop loading' : 'Reload page';
  reload.dataset.command = state.loading ? 'stop' : 'reload';
  document.body.classList.toggle('loading', state.loading);
  renderOrientation();
  const article = document.getElementById('article');
  article.disabled = state.article === 'na';
  article.setAttribute('aria-pressed', String(state.article === 'on'));
  const opening = state.menu && !state.picker &&
      (!document.body.classList.contains('menu-open') || document.documentElement.classList.contains('picking'));
  document.documentElement.classList.toggle('picking', state.picker);
  if ((!state.menu || state.picker) && typeof showKeyboard === 'function') showKeyboard(false);
  document.body.classList.toggle('menu-open', state.menu);
  if (opening) {
    clearError();
    const address = document.getElementById('address');
    address.value = /^https?:/.test(state.url) ? state.url : '';
    document.querySelector('.menu').scrollTop = 0;
    if (editOnOpen) editAddress();
    editOnOpen = false;
  }
}

document.getElementById('back').addEventListener('click', () => send('back'));
document.getElementById('article').addEventListener('click', () => send('article', state.article === 'on' ? 'off' : 'on'));
document.getElementById('forward').addEventListener('click', () => send('forward'));
function editAddress() {
  address.focus();
  address.select();
  showKeyboard(true);
}

document.getElementById('refresh').addEventListener('click', () => send(state.loading ? 'stop' : 'reload'));
document.getElementById('page').addEventListener('click', () => {
  if (state.menu && !state.picker) return editAddress();
  editOnOpen = true;
  send('menu', 'open');
});
document.getElementById('more').addEventListener('click', () => send('menu', state.menu && !state.picker ? 'close' : 'open'));
for (const button of document.querySelectorAll('[data-command]')) {
  button.addEventListener('click', () => send(button.dataset.command));
}

// What a person types: "example.com", "claude.ai/…" or a full address.
function toURL(text) {
  text = text.trim();
  if (!text) return '';
  if (/^https?:\/\//i.test(text)) return text;
  if (/^localhost(:\d+)?([/?#]|$)/i.test(text)) return 'http://' + text;
  if (/^[a-z][a-z0-9+.-]*:(?!\d+(?:[/?#]|$))/i.test(text)) return '';
  return 'https://' + text;
}

document.getElementById('go').addEventListener('submit', (event) => {
  event.preventDefault();
  const url = toURL(document.getElementById('address').value);
  if (url && URL.canParse(url)) {
    send('go', url);
    return;
  }
  address.setAttribute('aria-invalid', 'true');
  document.querySelector('label[for=address]').textContent =
      'Check the address. Try example.com or a full web address.';
  address.focus();
});

// The address field types with KOSurf's keyboard (keyboard.js): the Kobo
// offers none to other programs.
const address = document.getElementById('address');
const keyboard = document.getElementById('keyboard');

function clearError() {
  if (!address.hasAttribute('aria-invalid')) return;
  address.removeAttribute('aria-invalid');
  document.querySelector('label[for=address]').textContent = 'Open an address';
}
address.addEventListener('input', clearError);

function insert(text) {
  clearError();
  const start = address.selectionStart ?? address.value.length;
  const end = address.selectionEnd ?? start;
  address.value = address.value.slice(0, start) + text + address.value.slice(end);
  address.setSelectionRange(start + text.length, start + text.length);
}

function erase() {
  clearError();
  let start = address.selectionStart ?? address.value.length;
  const end = address.selectionEnd ?? start;
  if (start === end && start > 0) start -= 1;
  address.value = address.value.slice(0, start) + address.value.slice(end);
  address.setSelectionRange(start, start);
}

const addressKeys = kosurfKeyboard(keyboard, [...KOSURF_KEY_ROWS,
  [{key: 'symbols', label: '#+=', cls: 'wide label'},
   {key: 'hide', label: 'Hide', cls: 'label'}, '/',
   {key: ' ', label: 'Space', cls: 'space label'}, '.',
   {key: '.com', cls: 'label'}, {key: 'open', label: 'Open', cls: 'wide label open'}]],
  (key, text) => {
    if (key === 'char') insert(text);
    else if (key === 'delete') erase();
    else if (key === 'hide') showKeyboard(false);
    else if (key === 'open') document.getElementById('go').requestSubmit();
  });

function showKeyboard(show) {
  keyboard.hidden = !show;
  document.body.classList.toggle('typing', show);
  if (!show) {
    addressKeys.reset();
    address.blur();
  }
}

address.addEventListener('focus', () => showKeyboard(true));
address.addEventListener('pointerdown', () => showKeyboard(true));

// Screen orientation popover: Auto-rotate, Portrait, Landscape.
const ORIENTATION_NAMES = { auto: 'Auto-rotate', portrait: 'Portrait', landscape: 'Landscape' };
const orientationButton = document.getElementById('orientation');
const orientationOptions = document.getElementById('orientation-options');
const turn = document.getElementById('turn');
turn.addEventListener('click', () => send('menu', state.picker ? 'close' : 'orientation'));
function showOrientation(show) {
  orientationOptions.hidden = !show;
  orientationButton.setAttribute('aria-expanded', String(show));
}
function renderOrientation() {
  document.getElementById('orientation-value').textContent =
      ORIENTATION_NAMES[state.orientation] || ORIENTATION_NAMES.auto;
  for (const option of orientationOptions.querySelectorAll('[data-orientation]')) {
    option.setAttribute('aria-checked', String(option.dataset.orientation === state.orientation));
  }
  turn.dataset.mode = state.orientation;
  turn.setAttribute('aria-label', 'Screen orientation, ' + ORIENTATION_NAMES[state.orientation]);
  turn.setAttribute('aria-expanded', String(state.picker));
  if (state.picker) showOrientation(true);
  else if (!state.menu || document.documentElement.classList.contains('picking')) showOrientation(false);
}
orientationButton.addEventListener('click', (event) => {
  event.stopPropagation();
  showOrientation(orientationOptions.hidden);
  if (!orientationOptions.hidden) orientationOptions.scrollIntoView({ block: 'nearest' });
});
for (const option of orientationOptions.querySelectorAll('[data-orientation]')) {
  option.addEventListener('click', (event) => {
    event.stopPropagation();
    showOrientation(false);
    send('orientation', option.dataset.orientation);
  });
}
// A tap anywhere else closes the popover without choosing.
document.addEventListener('click', (event) => {
  if (orientationOptions.hidden || orientationOptions.contains(event.target)) return;
  if (state.picker) {
    if (!event.target.closest('.bar')) send('menu', 'close');
  } else showOrientation(false);
});
document.addEventListener('keydown', (event) => {
  if (event.key !== 'Escape') return;
  if (state.picker) send('menu', 'close');
  else showOrientation(false);
});

window.addEventListener('hashchange', render);
render();
