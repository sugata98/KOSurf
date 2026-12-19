// kosurf library. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// Shows window.KOSURF_LIBRARY, written by the shell (chromium/shell/library.cc)
// into library-data.js each time the library opens.
'use strict';

const entries = window.KOSURF_LIBRARY || [];
const folder = window.KOSURF_LIBRARY_FOLDER || '/mnt/onboard/kosurf';

// "Today", "Yesterday", "3 March" or "3 March 2025": what a reader would say.
function when(seconds) {
  if (!seconds) return '';
  const date = new Date(seconds * 1000);
  const today = new Date();
  const days = Math.round(
      (new Date(today.toDateString()) - new Date(date.toDateString())) / 86400000);
  if (days === 0) return 'Today';
  if (days === 1) return 'Yesterday';
  const options = {day: 'numeric', month: 'long'};
  if (date.getFullYear() !== today.getFullYear()) options.year = 'numeric';
  return date.toLocaleDateString(undefined, options);
}

// Share of the page read, 0 to 1, saved by the shell when you leave a page.
function progress(entry) {
  const p = Number(entry.progress);
  return p > 0 ? Math.min(p, 1) : 0;
}

function render() {
  const list = document.getElementById('list');
  list.textContent = '';
  for (const entry of entries) {
    const item = document.createElement('li');
    const row = document.createElement('a');
    row.className = 'row';
    row.href = entry.url;

    const title = document.createElement('span');
    title.className = 'title';
    title.textContent = entry.title;

    const date = document.createElement('span');
    date.className = 'when';
    date.textContent = when(entry.modified);

    row.append(title, date);

    const read = progress(entry);
    if (read >= 0.98) {
      const done = document.createElement('span');
      done.className = 'file';
      done.textContent = 'Finished';
      row.append(done);
    } else if (read > 0) {
      const rule = document.createElement('span');
      rule.className = 'read';
      rule.style.width = Math.round(read * 100) + '%';
      rule.setAttribute('aria-label', Math.round(read * 100) + '% read');
      row.append(rule);
    }

    item.append(row);
    list.append(item);
  }

  document.getElementById('count').textContent = entries.length === 1
      ? '1 saved page' : entries.length + ' saved pages';
  document.getElementById('empty').hidden = entries.length > 0;
  document.getElementById('folder').textContent = folder;
}

render();
