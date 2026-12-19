// kosurf on-screen keyboard. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// The Kobo offers its keyboard only inside Nickel, so kosurf draws its own.
// One component, two layouts: the address field in the toolbar, and text
// fields on web pages (keyboard.html).
//
//   const kb = kosurfKeyboard(container, rows, (key, text) => { ... });
//
// rows: arrays of keys, each a one-character string or
//   {key, label, cls}. onKey gets ('char', text) for a character, with Shift
//   applied, or (key) for a named key such as 'delete' or 'enter'.
'use strict';

window.kosurfKeyboard = function(container, rows, onKey) {
  let shift = false;

  for (const row of rows) {
    for (const spec of row) {
      const k = typeof spec === 'string' ? {key: spec} : spec;
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.key = k.key;
      button.textContent = k.label || k.key;
      if (k.cls) button.className = k.cls;
      if (k.key === 'shift') button.setAttribute('aria-pressed', 'false');
      container.append(button);
    }
  }

  function setShift(on) {
    shift = on;
    const button = container.querySelector('[data-key=shift]');
    if (button) {
      button.classList.toggle('on', on);
      button.setAttribute('aria-pressed', String(on));
    }
    for (const b of container.querySelectorAll('button')) {
      if (b.dataset.key.length === 1 && /[a-z]/.test(b.dataset.key)) {
        b.textContent = on ? b.dataset.key.toUpperCase() : b.dataset.key;
      }
    }
  }

  // A key must never take focus: the field being typed into keeps it.
  container.addEventListener('pointerdown', (event) => event.preventDefault());
  container.addEventListener('mousedown', (event) => event.preventDefault());
  container.addEventListener('click', (event) => {
    const button = event.target.closest('button');
    if (!button) return;
    const key = button.dataset.key;
    if (key === 'shift') {
      setShift(!shift);
      return;
    }
    // Named keys are words; characters are one character or a short run
    // like ".com".
    if (/^[a-z]{2,}$/.test(key)) {
      onKey(key);
      return;
    }
    onKey('char', shift && key.length === 1 ? key.toUpperCase() : key);
    if (shift) setShift(false);  // Shift lasts one letter, as on a phone.
  });

  return {reset: () => setShift(false)};
};

// The rows both layouts share: digits, letters, Shift and Delete.
window.KOSURF_KEY_ROWS = [
  '1234567890'.split(''),
  'qwertyuiop'.split(''),
  'asdfghjkl-'.split(''),
  [{key: 'shift', label: 'Shift', cls: 'label'}, ...'zxcvbnm'.split(''),
   {key: 'delete', label: 'Delete', cls: 'wide label'}],
];
