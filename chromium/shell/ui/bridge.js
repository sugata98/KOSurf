// kosurf: how kosurf's own pages talk to the shell.
// Copyright (C) 2026 Sugata Roy. GPL-3.0-or-later.
//
// A page asks for an action by setting its title to
// "kosurf:<n>:<command>[:<argument>]". <n> changes with every request, so
// the same command twice is two requests. The argument is URI-encoded,
// because a title loses leading and trailing spaces. See
// chromium/shell/toolbar.h.
'use strict';

window.kosurfSend = (() => {
  let sequence = Date.now();
  return (command, argument) => {
    sequence += 1;
    document.title = 'kosurf:' + sequence + ':' + command +
        (argument === undefined ? '' : ':' + encodeURIComponent(argument));
  };
})();
