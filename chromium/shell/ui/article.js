// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Article mode: sets any page in KOSurf's reading format and puts it back.
//
// The format is the one the hand-made Kobo edition of an article uses:
// ink on white paper, one column about 36 ems wide, large serif text, bold
// sans headings over a rule, outlined cards and buttons instead of colour
// fills, and no motion running by itself. Diagrams keep their own drawing;
// one drawn for a dark page is turned light. A diagram that animates gets
// Play, Back and Next, so it moves one still frame at a time, when asked.
//
// The page is changed in place, not copied: its own scripts, buttons and
// fields keep working. KOSurf runs this in its isolated world, which shares
// the page's document but not its scripts, as
//   kosurfArticle(true)   // on, or refresh after the page changed
//   kosurfArticle(false)  // back as the page was
// Everything it adds is marked data-kosurf-article and removed again.

(() => {
  if (window.kosurfArticle) return;

  const MARK = 'data-kosurf-article';
  const STEPS = 8;
  const STEP_MS = 900;
  // Things that are not reading: kept out of the article.
  const CHROME = 'nav[aria-label*="breadcrumb" i], aside, [role=complementary],' +
      ' [role=banner] nav, [aria-label*="share" i], [class*="newsletter" i],' +
      ' [class*="cookie" i], [id*="cookie" i], [class*="advert" i]';
  const MEDIA = 'svg, canvas, img, video, picture, iframe, math';
  const SKIP = new Set(['SCRIPT', 'STYLE', 'LINK', 'META', 'TEMPLATE', 'NOSCRIPT']);

  const INK = '#101618';
  const ACCENT = '#155552';
  const CSS = `
html[${MARK}] {
  --k-size: clamp(19px, 3vw, 32px);
  background: #fff !important;
  color-scheme: light !important;
  scroll-padding-top: 0 !important;
}
html[${MARK}], html[${MARK}] body {
  height: auto !important; min-height: 0 !important; overflow-x: hidden !important;
}
html[${MARK}] body:not([${MARK}~=root]) {
  background: #fff !important; color: ${INK} !important;
  margin: 0 !important; padding: 0 !important; min-width: 0 !important;
}
html[${MARK}] * { transition: none !important; scroll-behavior: auto !important; }
[${MARK}~=off] { display: none !important; }
[${MARK}~=chain] {
  display: block !important; position: static !important; transform: none !important;
  width: auto !important; max-width: none !important; height: auto !important;
  min-height: 0 !important; margin: 0 !important; padding: 0 !important;
  border: 0 !important; background: none !important; overflow: visible !important;
}
[${MARK}~=static] { position: static !important; }
[${MARK}~=title] {
  display: block !important; max-width: 36em !important; margin: 0 auto !important;
  padding: 1.2em 5vw 0 !important; box-sizing: content-box !important; background: #fff !important;
  font: 700 calc(var(--k-size) * 1.88)/1.12 "Noto Sans", "DejaVu Sans", sans-serif !important;
  letter-spacing: -.02em !important; color: ${INK} !important; text-align: left !important;
}
[${MARK}~=root] {
  display: block !important; position: static !important; float: none !important;
  width: auto !important; max-width: 32.4em !important; height: auto !important;
  margin: 0 auto !important; padding: 1.2em min(5vw, 1.8em) 3em !important; box-sizing: content-box !important;
  overflow: visible !important; transform: none !important;
  font: 400 var(--k-size)/1.52 Literata, Georgia, "DejaVu Serif", serif !important;
  color: ${INK} !important; background: #fff !important; text-align: left !important;
}
[${MARK}~=root] :where(:not(svg, svg *, [${MARK}~=figure], [${MARK}~=figure] *)) {
  color: inherit !important;
  background-color: transparent !important; background-image: none !important;
  box-shadow: none !important; text-shadow: none !important;
  font-family: inherit !important; font-size: revert !important; line-height: inherit !important;
  letter-spacing: normal !important; word-spacing: normal !important;
  max-width: 100% !important; min-width: 0 !important;
}
[${MARK}~=root] [${MARK}~=small] { font-size: .85em !important; line-height: 1.4 !important; }
[${MARK}~=root] [${MARK}~=big] {
  font: 700 1.45em/1.12 "Noto Sans", "DejaVu Sans", sans-serif !important; letter-spacing: -.02em !important;
}
[${MARK}~=root] :is(h1, h2, h3, h4, h5, h6) {
  font-family: "Noto Sans", "DejaVu Sans", sans-serif !important; font-weight: 700 !important;
  line-height: 1.12 !important; letter-spacing: -.02em !important; color: ${INK} !important;
  margin: 1.1em 0 .5em !important; text-transform: none !important;
}
[${MARK}~=root] h1 { font-size: 1.88em !important; margin-top: .4em !important; }
[${MARK}~=root] h2 {
  font-size: 1.45em !important; border-top: 2px solid ${INK} !important;
  padding-top: .7em !important; margin-top: 1.6em !important;
}
[${MARK}~=root] h3 { font-size: 1.08em !important; }
[${MARK}~=root] :is(h4, h5, h6) { font-size: 1em !important; }
[${MARK}~=root] p { margin: 0 0 1em !important; }
[${MARK}~=root] :is(ul, ol) { padding-left: 1.25em !important; margin: 0 0 1em !important; }
[${MARK}~=root] li { margin-bottom: .5em !important; }
[${MARK}~=root] a { color: #064d50 !important; text-decoration: underline !important; text-underline-offset: .15em; }
[${MARK}~=root] :is(b, strong, th) { font-weight: 700 !important; }
[${MARK}~=root] :is(small, figcaption, caption, sub, sup) { font-size: .85em !important; }
[${MARK}~=root] :is(pre, code, kbd, samp, tt) { font-family: "DejaVu Sans Mono", monospace !important; }
[${MARK}~=root] code { font-size: .85em !important; overflow-wrap: anywhere; }
[${MARK}~=root] pre {
  font-size: .78em !important; line-height: 1.45 !important; white-space: pre-wrap !important;
  overflow-wrap: anywhere; padding: .85em !important; margin: .85em 0 !important;
  border: 1px solid #6c7878 !important; border-left: .22em solid ${ACCENT} !important; border-radius: 0 !important;
}
[${MARK}~=root] pre code { font-size: 1em !important; }
[${MARK}~=root] blockquote {
  margin: 0 0 1em !important; padding: 0 0 0 .8em !important;
  border-left: .22em solid ${ACCENT} !important; font-style: italic !important;
}
[${MARK}~=root] :is(details, [${MARK}~=card]) {
  border: 1px solid #6c7878 !important; border-left: .22em solid ${ACCENT} !important;
  border-radius: 0 !important; padding: .85em !important;
}
[${MARK}~=root] summary { font-weight: 700 !important; }
[${MARK}~=root] hr { border: 0 !important; border-top: 2px solid ${INK} !important; margin: 1.4em 0 !important; }
[${MARK}~=root] table { border-collapse: collapse !important; width: 100% !important; font-size: .85em !important; }
[${MARK}~=root] :is(td, th) { border: 1px solid #6c7878 !important; padding: .35em .5em !important; text-align: left !important; }
[${MARK}~=root] :is(img, video, canvas, iframe, picture) { max-width: 100% !important; height: auto !important; }
[${MARK}~=root] svg { max-width: 100% !important; }
[${MARK}~=root] [${MARK}~=grid] { grid-template-columns: repeat(2, minmax(0, 1fr)) !important; }
[${MARK}~=root] [${MARK}~=wrap] { flex-wrap: wrap !important; overflow: visible !important; }
[${MARK}~=root] :is(button, select, textarea, [role=button],
    input:not([type=checkbox], [type=radio], [type=range], [type=hidden])):not(svg *) {
  font: 700 .85em/1.4 "Noto Sans", "DejaVu Sans", sans-serif !important;
  color: #15282a !important; background: #fff !important;
  border: 2px solid #173838 !important; border-radius: .28em !important;
  padding: .55em .75em !important; min-height: 2.4em; margin: .2em .25em .2em 0 !important;
  opacity: 1 !important;
}
[${MARK}~=root] :is(input, textarea) { font-weight: 400 !important; }
[${MARK}~=root] :is(button, [role=button], [role=tab]):is([aria-pressed=true], [aria-selected=true], [aria-current]) {
  background: #103e40 !important; color: #fff !important;
}
[${MARK}~=root] :is(button, input, select):disabled { border-style: dashed !important; color: #595959 !important; }
[${MARK}~=figure] { margin-block: .6em !important; border-radius: 0 !important; box-shadow: none !important; }
[${MARK}~=dark] { filter: invert(1) hue-rotate(180deg) !important; }
[${MARK}~=dark] :is(img, video, picture) { filter: invert(1) hue-rotate(180deg) !important; }
[${MARK}~=player] {
  display: flex !important; flex-wrap: wrap; align-items: center; gap: .3em;
  margin: .4em 0 1.2em !important; padding: .5em 0 !important; float: none !important;
  border-top: 2px solid ${INK}; border-bottom: 2px solid ${INK};
  font: 400 var(--k-size)/1.4 "Noto Sans", "DejaVu Sans", sans-serif !important; color: ${INK} !important;
}
[${MARK}~=player] button { min-width: 4.6em; }
[${MARK}~=player] button.play { background: #103e40 !important; color: #fff !important; }
[${MARK}~=player] span { font: 700 .78em sans-serif !important; margin-left: .4em; }
[${MARK}~=root] [${MARK}~=stack] { grid-template-columns: minmax(0, 1fr) !important; }
[${MARK}~=root] :is(header, section, footer) { padding: 0 !important; margin: 0 auto !important; }
[${MARK}~=root] :is(nav a, a.btn) {
  display: inline-block !important; padding: .55em .75em !important; border: 2px solid #173838 !important;
  font: bold .85em/1.4 sans-serif !important; border-radius: .28em !important; text-decoration: none !important;
}
[${MARK}~=root] a.btn { color: white !important; background: #103e40 !important; }
[${MARK}~=root] :is(.meter, .bar .t) { background: #eee !important; border: 1px solid; height: .72em !important; }
[${MARK}~=root] :is(.meter, .bar .t) i { background: #124846 !important; }
[${MARK}~=root] [${MARK}~=slides] { background: white !important; filter: none !important; border: 0 !important; padding: 0 !important; }
[${MARK}~=slides] svg { filter: none !important; margin: 0 !important; }
[${MARK}~=slides] svg :is([fill="#5a6ff0"], [fill="#3b4fd8"]) { fill: #374899 !important; }
[${MARK}~=slides] svg [fill="#4fc1c6"] { fill: #06504d !important; }
[${MARK}~=slides] svg [fill="#2a2a1a"] { fill: #fffbe3 !important; }
[${MARK}~=slides] svg [stroke="#4fc1c6"] { stroke: #06504d !important; }
[${MARK}~=slides] svg [stroke="#f7e463"] { stroke: #694204 !important; }
[${MARK}~=slides] svg * { animation: none !important; }
[${MARK}~=slides] svg text { fill: #17282b !important; }
[${MARK}~=slides] svg :is(rect, ellipse, path):is([fill="#1a2760"],[fill="#22317a"],[fill="#10343a"]) { fill: #e5efee !important; }
[${MARK}~=slides] .keyrow { opacity: 1 !important; }
[${MARK}~=slides] .draw { stroke-dashoffset: 0 !important; }
[${MARK}~=slides] circle:has(animateMotion) { visibility: hidden; }
[${MARK}~=slides] #tokens circle { visibility: visible; }
[${MARK}~=root] .pills button { width: 47% !important; }
[${MARK}~=root] .src { border-top: .32em solid #144f4a; padding-top: .85em; font-family: sans-serif !important; }
[${MARK}~=root] .fig b { color: #124846 !important; }
[${MARK}~=root] [${MARK}~=player] button.play { background: #103e40 !important; color: white !important; }
`;

  const cleanup = [];
  let activeStop = null;
  let on = false;
  let marked = [];     // [element, previous value of MARK or null]
  let added = [];      // elements this script put in the page
  let held = [];       // {animation, time, running}
  let players = new Map();  // group element -> player
  let style = null;

  const mark = (el, word) => {
    const before = el.getAttribute(MARK);
    if (before !== null && before.split(' ').includes(word)) return;
    if (!marked.some(([e]) => e === el)) marked.push([el, before]);
    el.setAttribute(MARK, before ? before + ' ' + word : word);
  };
  const has = (el, word) => (el.getAttribute(MARK) || '').split(' ').includes(word);
  const text = (el) => (el.textContent || '').replace(/\s+/g, ' ').trim().length;

  // The colour an element is seen on: its own, or the nearest painted one
  // behind it. White when nothing is painted.
  function rgba(color) {
    const m = color.match(/rgba?\(([^)]+)\)/);
    if (!m) return [255, 255, 255, 0];
    const v = m[1].split(/[ ,/]+/).filter(Boolean).map(Number);
    return [v[0], v[1], v[2], v.length > 3 ? v[3] : 1];
  }
  function paint(el) {
    const c = rgba(getComputedStyle(el).backgroundColor);
    return c[3] > 0.5 ? c : null;
  }
  function seenOn(el) {
    for (let e = el; e && e.nodeType === 1; e = e.parentElement) {
      const c = paint(e);
      if (c) return c;
    }
    return [255, 255, 255, 1];
  }
  const dark = (c) => (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255 < 0.42;
  const same = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) < 24;

  // The article: the deepest element holding most of the page's reading
  // text. A page that is all article (an artifact, a saved file) keeps its
  // body.
  function findRoot() {
    const body = document.body;
    const holds = new Map();
    let total = 0;
    for (const el of body.querySelectorAll('p, li, pre, blockquote, dd, td, h2, h3, figcaption')) {
      if (el.closest(CHROME) || el.closest('nav, footer')) continue;
      const n = text(el);
      if (n < 25) continue;
      total += n;
      for (let a = el.parentElement; a && a !== body; a = a.parentElement)
        holds.set(a, (holds.get(a) || 0) + n);
    }
    let root = body;
    if (total < 300) return root;
    for (;;) {
      let next = null;
      for (const child of root.children)
        if ((holds.get(child) || 0) >= 0.7 * total) next = child;
      if (!next) return root;
      root = next;
    }
  }

  // Hide everything beside the path from <body> down to `keep`.
  function isolate(keep, top) {
    for (let node = keep; node && node !== top; node = node.parentElement) {
      const parent = node.parentElement;
      if (!parent) break;
      for (const sibling of parent.children) {
        if (sibling === node || SKIP.has(sibling.tagName) || has(sibling, 'player')) continue;
        if (!sibling.contains(titleOf.title)) mark(sibling, 'off');
      }
      if (parent !== top) mark(parent, 'chain');
    }
  }
  const titleOf = { title: null };

  // Look at the page as it was drawn, before restyling it.
  function survey(root) {
    const base = parseFloat(getComputedStyle(root).fontSize) || 16;
    const skip = new Set();
    let count = 0;
    for (const el of root.querySelectorAll('*')) {
      if (++count > 6000) break;
      if (SKIP.has(el.tagName) || has(el, 'player')) continue;
      if (el instanceof SVGElement && el.tagName.toLowerCase() !== 'svg') continue;
      let inside = false;
      for (const s of skip) if (s.contains(el)) { inside = true; break; }
      if (inside) continue;
      const cs = getComputedStyle(el);
      if (cs.display === 'none') continue;
      if (el.matches(CHROME)) { mark(el, 'off'); continue; }
      if (cs.position === 'fixed' || cs.position === 'sticky') mark(el, 'static');

      const tag = el.tagName.toLowerCase();
      const box = el.getBoundingClientRect();
      const area = box.width * box.height;
      const own = paint(el);
      const behind = el.parentElement ? seenOn(el.parentElement) : [255, 255, 255, 1];
      const standsOut = own && !same(own, behind);
      const media = el.querySelector(MEDIA) !== null;
      const words = text(el);

      // Diagrams: a drawing, or a painted panel that is mostly picture.
      if ((tag === 'svg' || tag === 'canvas') && area > 2500) {
        mark(el, 'figure');
        if (dark(seenOn(el))) mark(el, 'dark');
        skip.add(el);
        continue;
      }
      // A section with a diagram and prose is still a reading section.
      if (standsOut && area > 20000 && media && !el.querySelector('p, h1, h2, h3, input, button') &&
          el.querySelectorAll(MEDIA).length === 1 &&
          !el.matches('button, a, input, select, textarea')) {
        mark(el, 'figure');
        if (dark(own)) mark(el, 'dark');
        skip.add(el);
        continue;
      }
      // Cards: a painted box of text.
      if (standsOut && !media && words >= 40 && /^(block|flex|grid|list-item|flow-root)$/.test(cs.display) &&
          !el.matches('button, a, pre, code, td, th, tr, table, thead, tbody, details, summary'))
        mark(el, 'card');
      if (cs.display === 'grid' || cs.display === 'inline-grid') {
        const columns = cs.gridTemplateColumns.split(' ').filter((t) => /\d/.test(t)).length;
        if (columns >= 2 && (media || el.querySelector('p, pre, h1, h2, h3'))) mark(el, 'stack');
        else if (columns >= 3) mark(el, 'grid');
      }
      if ((cs.display === 'flex' || cs.display === 'inline-flex') && cs.flexDirection.startsWith('row'))
        mark(el, 'wrap');

      // Type that the page set apart by size, kept apart at the new size.
      if (/^h[1-6]$/.test(tag)) continue;
      const size = parseFloat(cs.fontSize);
      const parentSize = el.parentElement ? parseFloat(getComputedStyle(el.parentElement).fontSize) : base;
      if (words > 0 && size < 0.9 * parentSize) mark(el, 'small');
      else if (words > 0 && words < 40 && size > 1.3 * Math.max(parentSize, base) &&
               el.children.length === 0) mark(el, 'big');
    }
  }

  // Motion: one-off entrances are shown finished; anything that loops is
  // held still, and its diagram gets Play, Back and Next.
  function holdMotion() {
    for (const animation of document.getAnimations()) hold(animation);
  }
  function hold(animation) {
    if (held.some((h) => h.animation === animation)) return;
    const effect = animation.effect;
    const target = effect && effect.target;
    if (!target || has(target, 'player')) return;
    held.push({ animation, time: animation.currentTime, running: animation.playState === 'running' });
    const timing = effect.getComputedTiming();
    if (Number.isFinite(timing.endTime) && timing.iterations !== Infinity) {
      try { animation.finish(); } catch { animation.pause(); }
      return;
    }
    animation.pause();
    const group = groupOf(target);
    if (!group) return;
    let player = players.get(group);
    if (!player) {
      player = makePlayer(group);
      players.set(group, player);
    }
    player.add(animation);
  }
  function groupOf(target) {
    let el = target;
    if (el instanceof SVGElement && el.ownerSVGElement) {
      while (el.ownerSVGElement) el = el.ownerSVGElement;
    }
    const figure = el.closest(`[${MARK}~=figure]`);
    if (figure) return figure;
    for (let e = el; e && e !== document.body; e = e.parentElement) {
      const box = e.getBoundingClientRect();
      if (box.width * box.height > 40000) return e;
    }
    return null;
  }
  function makePlayer(group, count = STEPS, paintFrame, initial = 0, delay = STEP_MS) {
    const animations = [];
    const bar = document.createElement('div');
    bar.setAttribute(MARK, 'player');
    bar.setAttribute('role', 'group');
    bar.setAttribute('aria-label', 'Diagram motion');
    let step = initial;
    let timer = null;
    const button = (label, fn) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.textContent = label;
      b.addEventListener('click', (event) => { event.stopPropagation(); fn(); });
      bar.appendChild(b);
      return b;
    };
    const span = () => Math.max(...animations.map((a) => {
      const t = a.effect.getComputedTiming();
      return (t.delay || 0) + (t.duration || 0);
    }), 1);
    const show = () => {
      if (paintFrame) paintFrame(step);
      const t = (span() * step) / count;
      for (const a of animations) a.currentTime = t;
      back.disabled = step === 0;
      next.disabled = step === count - 1;
      play.textContent = timer ? 'Pause' : step === count - 1 ? 'Replay' : 'Play';
      status.textContent = `${step + 1} / ${count}`;
    };
    const stop = () => {
      clearInterval(timer);
      timer = null;
      if (activeStop === stop) activeStop = null;
      play.textContent = step === count - 1 ? 'Replay' : 'Play';
    };
    const go = (to) => { activeStop?.(); step = Math.max(0, Math.min(count - 1, to)); show(); };
    const play = button('Play', () => {
      if (timer) { stop(); show(); return; }
      if (step === count - 1) step = 0;
      activeStop?.();
      activeStop = stop;
      timer = setInterval(() => {
        step++;
        if (step >= count - 1) stop();
        show();
      }, delay);
      show();
    });
    play.className = 'play';
    const back = button('Back', () => go(step - 1));
    const next = button('Next', () => go(step + 1));
    const status = document.createElement('span');
    bar.appendChild(status);
    group.after(bar);
    if (paintFrame) show();
    added.push(bar);
    return {
      add(animation) { animations.push(animation); show(); },
      stop, go,
    };
  }
  function prepareDiagrams(root) {
    // Freeze SVG timelines too. Web Animations does not report SMIL.
    const saved = new Map();
    for (const svg of root.querySelectorAll('svg')) {
      if (svg.ownerSVGElement || !svg.querySelector('animateMotion, animate, animateTransform')) continue;
      const paused = svg.animationsPaused();
      const time = svg.getCurrentTime();
      svg.pauseAnimations();
      saved.set(svg, time);
      cleanup.push(() => {
        svg.setCurrentTime(time);
        if (!paused) svg.unpauseAnimations();
      });
    }
    prepareMigration(root, saved);
    for (const svg of saved.keys()) {
      const group = groupOf(svg);
      if (!group || players.has(group)) continue;
      let duration = 0;
      for (const anim of svg.querySelectorAll('animateMotion, animate, animateTransform')) {
        try { duration = Math.max(duration, anim.getSimpleDuration()); } catch { /* indefinite */ }
      }
      if (duration > 0 && Number.isFinite(duration))
        players.set(group, makePlayer(group, STEPS, i => svg.setCurrentTime(duration * i / STEPS)));
    }
    const stop = () => activeStop?.();
    document.addEventListener('visibilitychange', stop);
    cleanup.push(() => document.removeEventListener('visibilitychange', stop));
  }

  // The local migration explainer has authored semantic steps. CSS timing
  // alone cannot infer its phase selector, row order or staggered lanes.
  function prepareMigration(root, saved) {
    if (location.protocol !== 'file:') return;
    const all = selector => Array.from(root.querySelectorAll(selector));
    const stages = all('.stage');
    const db = all('#pgGrid .pgdb');
    const ring = root.querySelector('.fdbring');
    const rows = all('#keyRows .keyrow');
    const phases = all('#phasePills button[type=button][aria-pressed]');
    const tokens = all('#tokens circle');
    const curves = all('#queueSvg .draw');
    if (stages.length !== 5 || db.length !== 77 || !ring || rows.length !== 5 ||
        phases.length !== 4 || tokens.length !== 10 || curves.length !== 2 ||
        !stages[2].querySelector('#phaseSvg') || !root.querySelector('#phaseNote')) return;

    for (const stage of stages) mark(stage, 'slides');
    for (const el of [...db, ring, ...rows, ...tokens, ...curves]) {
      const before = el.getAttribute('style');
      cleanup.push(() => before === null ? el.removeAttribute('style') : el.setAttribute('style', before));
    }
    const slides = (index, count, paint, start, delay) => {
      const player = makePlayer(stages[index], count, paint, start, delay);
      players.set(stages[index], player);
      return player;
    };
    slides(0, 4, i => {
      db.forEach((el, j) => el.style.opacity = j < i * 26 ? '.18' : '1');
      ring.style.opacity = i ? '1' : '.35';
    }, 0, 1800);
    slides(1, rows.length, i => {
      rows.forEach((el, j) => el.style.visibility = j <= i ? 'visible' : 'hidden');
    }, rows.length - 1, 1500);

    // Use the article's own selector to keep the text, bar and drawing
    // together. Selecting a phase also stops its six-second autoplay.
    const current = () => phases.findIndex(el => el.getAttribute('aria-pressed') === 'true');
    let selecting = false;
    const phase = slides(2, phases.length, i => {
      if (selecting) return;
      selecting = true;
      try { phases[i].click(); } finally { selecting = false; }
    }, Math.max(0, current()), 6000);
    const sync = () => {
      if (selecting || current() < 0) return;
      selecting = true;
      try { phase.go(current()); } finally { selecting = false; }
    };
    const pills = phases[0].parentElement;
    pills.addEventListener('click', sync);
    cleanup.push(() => pills.removeEventListener('click', sync));

    // Temporarily detach motion paths so each token has a fixed lane.
    for (const motion of all('#tokens animateMotion')) {
      const parent = motion.parentNode;
      motion.remove();
      cleanup.push(() => parent.appendChild(motion));
    }
    slides(3, 7, i => tokens.forEach((el, j) => {
      const lane = Math.max(0, Math.min(2, i - Math.floor(j / 2)));
      el.style.cx = (30 + 28 * (j % 5) + 225 * lane) + 'px';
      el.style.cy = (55 + 26 * (j % 3)) + 'px';
    }), 0, 1300);
    slides(4, 3, i => curves.forEach((el, j) => {
      el.style.visibility = i === 2 || i === j ? 'visible' : 'hidden';
    }), 2, 2400);
    saved.delete(stages[2].querySelector('svg'));
    saved.delete(stages[3].querySelector('svg'));
  }

  function onAnimationStart() {
    // A loop started later (on scroll, or by the page's script).
    if (on) holdMotion();
  }

  // Keep the reader on the same line through the change.
  function anchor() {
    const y = Math.min(innerHeight * 0.15, 120);
    for (let x = innerWidth * 0.3; x < innerWidth; x += innerWidth * 0.2) {
      let el = document.elementFromPoint(x, y);
      while (el && el !== document.body && text(el) < 20) el = el.parentElement;
      if (el && el !== document.body && el !== document.documentElement) {
        return { el, offset: el.getBoundingClientRect().top };
      }
    }
    return null;
  }
  function restore(at) {
    if (!at || !at.el.isConnected || at.el.getClientRects().length === 0) return;
    scrollBy(0, at.el.getBoundingClientRect().top - Math.max(0, at.offset));
  }

  function enable() {
    const at = scrollY > 0 ? anchor() : null;
    const root = findRoot();
    titleOf.title = root.querySelector('h1') ? null : document.querySelector('body h1');
    isolate(root, document.body);
    if (titleOf.title && !root.contains(titleOf.title)) {
      let top = titleOf.title;
      while (top.parentElement && !top.parentElement.contains(root)) top = top.parentElement;
      isolate(titleOf.title, top);
      if (top !== titleOf.title) mark(top, 'chain');
      mark(titleOf.title, 'title');
    }
    mark(root, 'root');
    survey(root);
    style = document.createElement('style');
    style.setAttribute(MARK, 'style');
    style.textContent = CSS;
    (document.head || document.documentElement).appendChild(style);
    added.push(style);
    document.documentElement.setAttribute(MARK, 'page');
    prepareDiagrams(root);
    holdMotion();
    document.addEventListener('animationstart', onAnimationStart, true);
    on = true;
    if (at) restore(at); else scrollTo(0, 0);
  }

  function disable() {
    const at = scrollY > 0 ? anchor() : null;
    document.removeEventListener('animationstart', onAnimationStart, true);
    for (const player of players.values()) player.stop();
    for (const undo of cleanup.splice(0).reverse()) undo();
    for (const el of added) el.remove();
    for (const [el, before] of marked) {
      if (before === null) el.removeAttribute(MARK);
      else el.setAttribute(MARK, before);
    }
    document.documentElement.removeAttribute(MARK);
    for (const { animation, time, running } of held) {
      try {
        if (time !== null) animation.currentTime = time;
        if (running) animation.play();
      } catch { /* The page removed it. */ }
    }
    marked = []; added = []; held = []; players = new Map(); style = null;
    on = false;
    if (at) restore(at); else scrollTo(0, 0);
  }

  window.kosurfArticle = (want) => {
    if (!document.body) return on;
    // An authored edition already provides its own players and layout.
    if (!on && document.querySelector('#phaseSvg .phaseFrame') &&
        document.querySelectorAll('.stage .step').length === 5) return false;
    if (on) disable();
    if (want) enable();
    return on;
  };
})();
