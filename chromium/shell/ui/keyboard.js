// KOSurf on-screen keyboard. Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// The Kobo offers its keyboard only inside Nickel, so KOSurf draws its own.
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
  let symbols = false;
  const letters = 'qwertyuiopasdfghjklzxcvbnm90';
  const marks = ':/?#&=%_+@!$*()[];-\',.<>|^"~';
  function setSymbols(on) {
    setShift(false);
    symbols = on;
    const toggle = container.querySelector('[data-key=symbols]');
    toggle.textContent = on ? 'ABC' : '#+=';
    toggle.setAttribute('aria-pressed', String(on));
    container.querySelector('[data-key=shift]').disabled = on;
    for (const b of container.querySelectorAll('[data-letter]')) {
      const char = b.dataset.letter;
      b.dataset.key = b.textContent = on ? marks[letters.indexOf(char)] : char;
    }
  }

  for (const row of rows) {
    for (const spec of row) {
      const k = typeof spec === 'string' ? {key: spec} : spec;
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.key = k.key;
      if (k.key.length === 1 && letters.includes(k.key)) button.dataset.letter = k.key;
      if (k.key === 'symbols') button.setAttribute('aria-pressed', 'false');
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
  // WPE can suppress the synthetic click when pointerdown is cancelled.
  // Handle taps directly and suppress the follow-up compatibility click.
  let held = null;
  let touched = -Infinity;
  container.addEventListener('touchstart', (event) => {
    event.preventDefault();
    held = event.touches.length === 1 ? event.target.closest('button') : null;
  }, {passive: false});
  container.addEventListener('touchcancel', () => { held = null; });
  container.addEventListener('touchend', (event) => {
    event.preventDefault();
    const button = held;
    held = null;
    touched = performance.now();
    const p = event.changedTouches[0];
    if (button && p && button.contains(document.elementFromPoint(p.clientX, p.clientY))) {
      press(button);
    }
  }, {passive: false});
  container.addEventListener('click', (event) => {
    if (event.detail && performance.now() - touched < 650) return;
    press(event.target.closest('button'));
  });
  function press(button) {
    if (!button || button.disabled) return;
    const key = button.dataset.key;
    if (key === 'symbols') return setSymbols(!symbols);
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
  }

  return {reset: () => { if (symbols) setSymbols(false); else if (shift) setShift(false); }};
};

// The rows both layouts share: digits, letters, Shift and Delete.
window.KOSURF_KEY_ROWS = [
  '1234567890'.split(''),
  'qwertyuiop'.split(''),
  'asdfghjkl'.split(''),
  [{key: 'shift', label: 'Shift', cls: 'wide label'}, ...'zxcvbnm'.split(''),
   {key: 'delete', label: 'Delete', cls: 'wide label'}],
];
