// kosurf library. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// Shows window.KOSURF_LIBRARY, written by the shell (chromium/shell/library.cc)
// into library-data.js each time the library opens: the page you are partway
// through, then every saved page as a contents page, grouped by when it was
// saved.
'use strict';

const entries = window.KOSURF_LIBRARY || [];
const folder = window.KOSURF_LIBRARY_FOLDER || '/mnt/onboard/kosurf';
const DAY = 86400000;

function daysAgo(seconds) {
  const date = new Date(seconds * 1000);
  const today = new Date();
  return Math.round(
      (new Date(today.toDateString()) - new Date(date.toDateString())) / DAY);
}

// "Today", "Yesterday", "10 December" or "14 November 2025".
function when(seconds) {
  if (!seconds) return '';
  const days = daysAgo(seconds);
  if (days === 0) return 'Today';
  if (days === 1) return 'Yesterday';
  const date = new Date(seconds * 1000);
  const options = {day: 'numeric', month: 'long'};
  if (date.getFullYear() !== new Date().getFullYear()) options.year = 'numeric';
  return date.toLocaleDateString(undefined, options);
}

// "Saved today", "Saved yesterday" or "Saved on 10 December".
function saved(seconds) {
  const text = when(seconds);
  if (!text) return '';
  if (text === 'Today' || text === 'Yesterday') return 'Saved ' + text.toLowerCase();
  return 'Saved on ' + text;
}

// Share of the page read, 0 to 1, saved by the shell when you leave a page.
function progress(entry) {
  const p = Number(entry.progress);
  return p > 0 ? Math.min(p, 1) : 0;
}

const finished = (entry) => progress(entry) >= 0.98;
const percent = (entry) => Math.max(1, Math.round(progress(entry) * 100)) + '%';

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

// The newest page you have started and not finished.
function currentEntry() {
  return entries.find((e) => progress(e) > 0 && !finished(e));
}

function renderCurrent(entry) {
  const link = el('a', 'current');
  link.href = entry.url;
  const ribbon = el('span', 'ribbon');
  ribbon.setAttribute('aria-hidden', 'true');
  const meter = el('div', 'meter');
  const track = el('div', 'track');
  const fill = el('div', 'fill');
  fill.style.width = Math.round(progress(entry) * 100) + '%';
  track.append(fill);
  meter.append(track, el('span', 'read', percent(entry) + ' read'));
  link.append(ribbon, el('div', 'eyebrow', 'Continue reading'),
              el('div', 'title', entry.title), meter,
              el('div', 'when', saved(entry.modified)));
  document.getElementById('current').append(link);
}

// Groups say something true: how long ago a page was saved.
function group(entry) {
  const days = daysAgo(entry.modified);
  if (days < 7) return 'Last 7 days';
  if (!entry.modified) return 'Earlier';
  return new Date(entry.modified * 1000).toLocaleDateString(undefined,
      {month: 'long', year: 'numeric'});
}

function renderRow(entry) {
  const item = el('li');
  const row = el('a', 'row');
  row.href = entry.url;
  let state = 'New';
  let label = 'not started';
  if (finished(entry)) {
    state = 'Done';
    label = 'finished';
  } else if (progress(entry) > 0) {
    state = percent(entry);
    label = state + ' read';
  }
  const stateNode = el('span', 'state' + (state === 'Done' ? ' done' : ''), state);
  stateNode.setAttribute('aria-label', label);
  const leader = el('span', 'leader');
  leader.setAttribute('aria-hidden', 'true');
  row.append(el('span', 'title', entry.title), leader, stateNode,
             el('span', 'when', when(entry.modified)));
  item.append(row);
  return item;
}

function render() {
  const current = currentEntry();
  if (current) renderCurrent(current);

  const contents = document.getElementById('contents');
  let section = null;
  let list = null;
  for (const entry of entries) {
    if (entry === current) continue;
    const name = group(entry);
    if (!section || section.dataset.name !== name) {
      section = el('section');
      section.dataset.name = name;
      list = el('ol');
      section.append(el('h2', '', name), list);
      contents.append(section);
    }
    list.append(renderRow(entry));
  }

  const count = entries.length;
  document.getElementById('count').textContent =
      count === 0 ? '' : count === 1 ? '1 page' : count + ' pages';
  document.getElementById('empty').hidden = count > 0;
  document.getElementById('empty-folder').textContent = folder;
  const colophon = document.getElementById('colophon');
  colophon.hidden = count === 0;
  colophon.textContent = 'Saved pages are read from ' + folder;
}

render();
