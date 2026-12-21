// KOSurf on WPE WebKit: the browser for the Kobo Libra Colour, drawn
// straight to the E Ink framebuffer.
//
// Screen, in the reader's orientation (KOSURF_ROTATION, degrees clockwise,
// then the reader's choice in the menu and the Kobo's tilt sensor):
//   toolbar   KOSurf's own page, ui/toolbar.html (the same toolbar and menu
//             as the Chromium build), in a second web view at scale 1
//   page      WPE WebKit at device scale 2
//   keyboard  shown when a text field on the page takes focus
//
// Runs inside the engine image, started by kosurf-wpe-guard as the browser's
// own user. Touches on the page go to WebKit as touch events; the keyboard
// sends key events. Refreshes go through KOSurf's libkosurf-eink.so.
//
//   kosurf-wpe [address]      browse (default: the start page)
//   kosurf-wpe --self-test    off-screen test with synthetic taps
//   kosurf-wpe --bench        off-screen engine benchmark (bench.html)
//   kosurf-wpe --ui-test      off-screen toolbar and menu pictures
//
// Environment:
//   KOSURF_ROTATION   0, 90, 180 or 270
//   KOSURF_TOUCH      swap|noswap, mirror-x, mirror-y (from KOReader)
//   KOSURF_HOME       saved profile and state (default /home/kosurf)
//   KOSURF_EINK_*     refresh settings, read by libkosurf-eink
//
// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
#include <wpe/webkit.h>
#include <wpe/fdo.h>
#include <wpe/unstable/fdo-shm.h>
#include <wayland-server.h>
#include <glib-unix.h>
#include <glib/gstdio.h>
#include <ft2build.h>
#include FT_FREETYPE_H

#include <dirent.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <linux/fb.h>
#include <linux/input.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

#include "cache.h"

typedef struct Browser Browser;
extern Browser *ks_open(const char *);
extern void ks_close(Browser *);
extern int ks_place(Browser *, int, const char *, const char *);
extern void ks_draw(Browser *, uint32_t *, int, int,
                    void (*)(int,int,int,int,int,int,const char *));
extern int ks_event(Browser *, int, int, int);
extern const char *ks_destination(Browser *);
extern void ks_reset(Browser *);
static Browser *browser;
static int native_home, committed;
static guint visit_timer;
static void draw_home(void);
static void home_event(int x, int y, int turn);

#define PW 1264  // panel, portrait
#define PH 1680
#define SCALE 2
#define BAR 112
#define KEY_ROW_H 112
#define KB_H (KEY_ROW_H * 5 + 30)
#define ENGINE_DIR "/opt/kosurf"
#define SWITCH_FILE "/tmp/run/artifact-navigation"
#define SWITCH_STATUS 42
#define NAVIGATION_LIMIT 4096

static const char *start_page = "file://" ENGINE_DIR "/start.html";


static gboolean artifact_requested;
static gboolean artifact_mode;
static gboolean artifact_committed;

static GUri *artifact_parse_https(const char *uri) {
  if (!uri) return NULL;
  GUri *parsed = g_uri_parse(uri, G_URI_FLAGS_ENCODED, NULL);
  if (!parsed) return NULL;
  int port = g_uri_get_port(parsed);
  if (g_ascii_strcasecmp(g_uri_get_scheme(parsed), "https") ||
      g_uri_get_userinfo(parsed) || !g_uri_get_host(parsed) ||
      (port != -1 && port != 443)) {
    g_uri_unref(parsed);
    return NULL;
  }
  return parsed;
}

static gboolean is_artifact_url(const char *uri) {
  g_autoptr(GUri) parsed = artifact_parse_https(uri);
  return parsed && !g_ascii_strcasecmp(g_uri_get_host(parsed), "claude.ai") &&
      g_str_has_prefix(g_uri_get_path(parsed), "/artifact/") &&
      g_uri_get_path(parsed)[sizeof("/artifact/") - 1];
}

// ---------------------------------------------------------------- screen
//
// Everything is drawn into a canvas in the reader's orientation (LW x LH),
// then copied to the panel, turned to match it. At 0 degrees the canvas is
// the framebuffer itself.

static int rotation;          // degrees clockwise
static int LW = PW, LH = PH;  // logical size
static uint32_t *canvas;      // LW x LH
static uint8_t *fb;           // visible framebuffer (BGRX, 32 bpp)
static int fb_stride = PW * 4;
static int fb_fd = -1;
static int selftest;

static struct {
  int (*open)(int);
  void (*damage)(int, int, int, int, long long);
  void (*interaction)(int, long long);
  void (*tick)(long long);
  void (*clean)(int);
  void (*close)(void);
} ek;

static long long now_ms(void) { return g_get_monotonic_time() / 1000; }

static inline uint32_t *px_at(int x, int y) { return canvas + (size_t)y * LW + x; }

// Copies a canvas rectangle to the panel and reports it to the E Ink library.
static void present(int x, int y, int w, int h) {
  if (x < 0) { w += x; x = 0; }
  if (y < 0) { h += y; y = 0; }
  if (x + w > LW) w = LW - x;
  if (y + h > LH) h = LH - y;
  if (w <= 0 || h <= 0) return;
  int px, py, pw, ph;
  switch (rotation) {
    case 90:  // panel (PW-1-ly, lx)
      for (int lx = x; lx < x + w; lx++) {
        uint32_t *row = (uint32_t *)(fb + (size_t)lx * fb_stride);
        for (int ly = y; ly < y + h; ly++) row[PW - 1 - ly] = *px_at(lx, ly);
      }
      px = PW - (y + h); py = x; pw = h; ph = w;
      break;
    case 180:  // panel (PW-1-lx, PH-1-ly)
      for (int ly = y; ly < y + h; ly++) {
        uint32_t *row = (uint32_t *)(fb + (size_t)(PH - 1 - ly) * fb_stride);
        const uint32_t *src = px_at(0, ly);
        for (int lx = x; lx < x + w; lx++) row[PW - 1 - lx] = src[lx];
      }
      px = PW - (x + w); py = PH - (y + h); pw = w; ph = h;
      break;
    case 270:  // panel (ly, PH-1-lx)
      for (int lx = x; lx < x + w; lx++) {
        uint32_t *row = (uint32_t *)(fb + (size_t)(PH - 1 - lx) * fb_stride);
        for (int ly = y; ly < y + h; ly++) row[ly] = *px_at(lx, ly);
      }
      px = y; py = PH - (x + w); pw = h; ph = w;
      break;
    default:  // the canvas is the framebuffer, unless its rows are padded
      if ((uint8_t *)canvas != fb)
        for (int ly = y; ly < y + h; ly++)
          memcpy(fb + (size_t)ly * fb_stride + (size_t)x * 4, px_at(x, ly), (size_t)w * 4);
      px = x; py = y; pw = w; ph = h;
  }
  if (ek.damage) ek.damage(px, py, pw, ph, now_ms());
}

static inline void put(int x, int y, int g) {
  if (x < 0 || y < 0 || x >= LW || y >= LH) return;
  *px_at(x, y) = 0xff000000u | (uint32_t)g << 16 | (uint32_t)g << 8 | (uint32_t)g;
}

static void fill(int x, int y, int w, int h, int g) {
  for (int j = y; j < y + h; j++)
    for (int i = x; i < x + w; i++) put(i, j, g);
}

static void frame_rect(int x, int y, int w, int h, int t, int g) {
  fill(x, y, w, t, g);
  fill(x, y + h - t, w, t, g);
  fill(x, y, t, h, g);
  fill(x + w - t, y, t, h, g);
}

static FT_Library ft;
static FT_Face face, bold;

static int text_width(FT_Face f, int px, const char *s) {
  FT_Set_Pixel_Sizes(f, 0, px);
  int w = 0;
  for (; *s; s++)
    if (!FT_Load_Char(f, (unsigned char)*s, FT_LOAD_DEFAULT))
      w += f->glyph->advance.x >> 6;
  return w;
}

// Draws text with its vertical centre at cy, blended over background bg.
static void text(FT_Face f, int px, int x, int cy, const char *s, int fg,
                 int bg, int maxx) {
  FT_Set_Pixel_Sizes(f, 0, px);
  int base = cy + (int)((f->size->metrics.ascender +
                         f->size->metrics.descender) / 2 / 64);
  for (; *s; s = g_utf8_next_char(s)) {
    if (FT_Load_Char(f, g_utf8_get_char(s), FT_LOAD_RENDER)) continue;
    FT_GlyphSlot g = f->glyph;
    if (x + (g->advance.x >> 6) > maxx) break;
    for (unsigned r = 0; r < g->bitmap.rows; r++)
      for (unsigned c = 0; c < g->bitmap.width; c++) {
        int a = g->bitmap.buffer[r * g->bitmap.pitch + c];
        if (a) put(x + g->bitmap_left + (int)c, base - g->bitmap_top + (int)r,
                   (fg * a + bg * (255 - a)) / 255);
      }
    x += g->advance.x >> 6;
  }
}

static void text_centered(FT_Face f, int px, int x, int y, int w, int h,
                          const char *s, int fg, int bg) {
  text(f, px, x + (w - text_width(f, px, s)) / 2, y + h / 2, s, fg, bg, x + w);
}

// ---------------------------------------------------------------- browser

static struct wpe_view_backend_exportable_fdo *exportable;
static struct wpe_view_backend *vb;
static WebKitWebView *view;
static GMainLoop *loop;
static const char *home = "/home/kosurf";
static const char *quit_reason = "exit";
static int view_h, kb_visible, loading, frames, page_stopped;
static int asleep;  // the sleep screen is up (see on_sleep)
static gboolean switching;
static char *artifact_return;
static char *retry_uri;
static guint retry_timer;
static unsigned retry_checks;

static char *navigation_path(const char *uri) {
  if (!uri || strlen(uri) > NAVIGATION_LIMIT || strpbrk(uri, "\r\n")) return NULL;
  if (!strcmp(uri, start_page)) return g_strdup(start_page);
  g_autoptr(GUri) parsed = g_uri_parse(uri, G_URI_FLAGS_ENCODED, NULL);
  if (!parsed || g_uri_get_userinfo(parsed) || !g_uri_get_host(parsed) ||
      (!g_str_equal(g_uri_get_scheme(parsed), "https") &&
       !g_str_equal(g_uri_get_scheme(parsed), "http"))) return NULL;
  return g_uri_to_string_partial(parsed, G_URI_HIDE_QUERY | G_URI_HIDE_FRAGMENT);
}

static gboolean is_claude_library(const char *uri) {
  g_autoptr(GUri) parsed = artifact_parse_https(uri);
  if (!parsed || g_ascii_strcasecmp(g_uri_get_host(parsed), "claude.ai")) return FALSE;
  const char *path = g_uri_get_path(parsed);
  return !strcmp(path, "/artifacts") || !strcmp(path, "/artifacts/") ||
      (g_str_has_prefix(path, "/chat/") && g_uuid_string_is_valid(path + strlen("/chat/")));
}

static void remember_library(const char *uri) {
  if (is_claude_library(uri) || (uri && !strcmp(uri, start_page))) {
    g_free(artifact_return);
    artifact_return = navigation_path(uri);
  }
}

static gboolean finish_switch(gpointer data) {
  (void)data;
  webkit_web_view_stop_loading(view);
  g_main_loop_quit(loop);
  return G_SOURCE_REMOVE;
}

static gboolean switch_browser(const char *uri) {
  if (selftest) return FALSE;
  if (switching) return TRUE;
  if (is_artifact_url(uri) == artifact_requested) return FALSE;

  g_autofree char *target = navigation_path(uri);
  if (!target) return FALSE;
  g_autofree char *record = g_strdup_printf("%s\n%s\n", target,
      artifact_return ? artifact_return : start_page);
  // GLib creates a temporary file and renames it into the private runtime directory.
  if (!g_file_set_contents_full(SWITCH_FILE, record, -1,
                               G_FILE_SET_CONTENTS_CONSISTENT, 0600, NULL)) {
    fprintf(stderr, "could not save browser navigation\n");
    return FALSE;
  }
  switching = TRUE;
  g_idle_add(finish_switch, NULL);
  return TRUE;
}

static char *read_switch(void) {
  struct stat st;
  if (g_lstat(SWITCH_FILE, &st) || !S_ISREG(st.st_mode) ||
      st.st_size > 2 * NAVIGATION_LIMIT + 2) return NULL;
  g_autofree char *record = NULL;
  gsize length = 0;
  gboolean read = g_file_get_contents(SWITCH_FILE, &record, &length, NULL);
  g_unlink(SWITCH_FILE);
  if (!read || strlen(record) != length) return NULL;
  g_auto(GStrv) lines = g_strsplit(record, "\n", 3);
  if (g_strv_length(lines) != 3 || *lines[2]) return NULL;
  g_autofree char *target = navigation_path(lines[0]);
  if (!target || strcmp(target, lines[0])) return NULL;
  remember_library(lines[1]);
  return g_steal_pointer(&target);
}

// ---------------------------------------------------------------- layout
//
// The toolbar and its menu are KOSurf's own page in a second web view along
// the top, BAR rows high; while the menu is open it covers the whole screen.
// The page sits under it, or fills the screen in full screen. Each view
// draws into its own buffer, and the canvas is put together from both (the
// orientation picker lets the page show through around it).
static WebKitWebView *ui_view;
static struct wpe_view_backend_exportable_fdo *ui_exp;
static struct wpe_view_backend *ui_vb;
static int page_top = BAR;          // canvas row of the page's first row
static int ui_h = BAR;              // canvas rows the toolbar covers
static int menu_open, picker_open, fullscreen;
static uint32_t *pagebuf, *uibuf;   // LW x LH each
// While only the orientation picker shows, the toolbar is taken from the
// bar and the picker's box, and the page from everywhere else: WebKit does
// not always clear the parts of a see-through page that it stops drawing.
static int pick_x0, pick_y0, pick_x1, pick_y1;
static void ui_update(void);

// Keyboard
enum { K_CHAR, K_SHIFT, K_DEL, K_LAYER, K_ENTER, K_HIDE };
typedef struct {
  int x, y, w, h, action;
  char label[8];
} Key;
static Key keys[64];
static int nkeys, layer, shift;

static void add_key(int *x, int y, int units10, int action, const char *label) {
  Key *k = &keys[nkeys++];
  k->x = *x;
  k->y = y;
  k->w = LW * units10 / 100;  // units10: tenths of a key
  k->h = KEY_ROW_H;
  k->action = action;
  snprintf(k->label, sizeof k->label, "%s", label);
  *x += k->w;
}

// The same keys as the Chromium build's keyboard (ui/keyboard.js): #+=
// turns the letters (and 9, 0) into punctuation in place.
static const char kb_letters[] = "qwertyuiopasdfghjklzxcvbnm90";
static const char kb_marks[] = ":/?#&=%_+@!$*()[];-',.<>|^\"~";

static void add_chars(int *x, int y, const char *chars) {
  for (; *chars; chars++) {
    const char *at = layer ? strchr(kb_letters, *chars) : NULL;
    char l[2] = {at ? kb_marks[at - kb_letters] : *chars, 0};
    add_key(x, y, 10, K_CHAR, l);
  }
}

// Ten keys across; rows as in the Chromium build, bottom row:
//   #+=  Hide  ,  Space  .  @  Enter
static void layout_keys(void) {
  nkeys = 0;
  int y = LH - KB_H + 15, x;
  x = 0; add_chars(&x, y, "1234567890");
  y += KEY_ROW_H; x = 0; add_chars(&x, y, "qwertyuiop");
  y += KEY_ROW_H; x = LW / 20; add_chars(&x, y, "asdfghjkl");
  y += KEY_ROW_H; x = 0;
  add_key(&x, y, 15, K_SHIFT, "Shift");
  add_chars(&x, y, "zxcvbnm");
  add_key(&x, y, 15, K_DEL, "Delete");
  y += KEY_ROW_H; x = 0;
  add_key(&x, y, 15, K_LAYER, layer ? "ABC" : "#+=");
  add_key(&x, y, 10, K_HIDE, "Hide");
  add_key(&x, y, 10, K_CHAR, ",");
  add_key(&x, y, 30, K_CHAR, " ");
  add_key(&x, y, 10, K_CHAR, ".");
  add_key(&x, y, 10, K_CHAR, "@");
  add_key(&x, y, 15, K_ENTER, "Enter");
}

// Outlined keys on paper; Enter is ink, and a key shows a touch by inverting.
static void draw_key(int i, int down) {
  Key *k = &keys[i];
  int ink = k->action == K_ENTER;
  int lit = (down != ink) || (k->action == K_SHIFT && shift) ||
            (k->action == K_LAYER && layer);
  int muted = k->action == K_SHIFT && layer;
  fill(k->x + 4, k->y + 4, k->w - 8, k->h - 8, lit ? 0 : 255);
  frame_rect(k->x + 4, k->y + 4, k->w - 8, k->h - 8, 2, 0);
  char l[8];
  snprintf(l, sizeof l, "%s", k->label);
  if (k->action == K_CHAR && shift && l[0] >= 'a' && l[0] <= 'z') l[0] -= 32;
  int is_space = !strcmp(l, " ");
  if (is_space) snprintf(l, sizeof l, "Space");
  int label = k->action != K_CHAR || is_space;
  text_centered(label && k->action == K_LAYER ? bold : face, label ? 30 : 40,
                k->x, k->y, k->w, k->h, l,
                lit ? 255 : muted ? 170 : 0, lit ? 0 : 255);
  present(k->x, k->y, k->w, k->h);
}

static void draw_keyboard(void) {
  layout_keys();
  fill(0, LH - KB_H, LW, KB_H, 255);
  fill(0, LH - KB_H, LW, 2, 0);
  for (int i = 0; i < nkeys; i++) draw_key(i, 0);
  present(0, LH - KB_H, LW, KB_H);
}

static void relayout(void);
static void compose(int y0, int y1);

static void show_keyboard(int on) {
  if (on == kb_visible) return;
  kb_visible = on;
  relayout();
  if (on) {
    draw_keyboard();
    webkit_web_view_evaluate_javascript(view,
        "document.activeElement&&document.activeElement.scrollIntoView&&"
        "document.activeElement.scrollIntoView({block:'center'})",
        -1, "kosurf", NULL, NULL, NULL, NULL);
  } else {
    // A busy page may not redraw for a while: take the keys away now so
    // they don't stay on screen. The page's next frame fills this area in.
    compose(LH - KB_H, LH);
  }
}

static void send_key(uint32_t sym) {
  struct wpe_input_keyboard_event e = {(uint32_t)now_ms(), sym, 0, true, 0};
  wpe_view_backend_dispatch_keyboard_event(vb, &e);
  e.pressed = false;
  wpe_view_backend_dispatch_keyboard_event(vb, &e);
}

static void go_to(const char *in) {
  char uri[2100];
  if (strstr(in, "://") || !strncmp(in, "about:", 6))
    snprintf(uri, sizeof uri, "%s", in);
  else if (strchr(in, '.') && !strchr(in, ' '))
    snprintf(uri, sizeof uri, "https://%s", in);
  else {
    char *q = g_uri_escape_string(in, NULL, FALSE);
    snprintf(uri, sizeof uri, "https://duckduckgo.com/html/?q=%s", q);
    g_free(q);
  }
  if (!switch_browser(uri) && (!artifact_mode || is_artifact_url(uri)))
    webkit_web_view_load_uri(view, uri);
}

static void go_back(void) {
  WebKitBackForwardList *history = webkit_web_view_get_back_forward_list(view);
  WebKitBackForwardListItem *back = webkit_back_forward_list_get_back_item(history);
  if (back) {
    if (!switch_browser(webkit_back_forward_list_item_get_uri(back)))
      webkit_web_view_go_back(view);
  } else if (artifact_requested) {
    switch_browser(artifact_return ? artifact_return : start_page);
  }
}

static void go_forward(void) {
  WebKitBackForwardList *history = webkit_web_view_get_back_forward_list(view);
  WebKitBackForwardListItem *next = webkit_back_forward_list_get_forward_item(history);
  if (next && !switch_browser(webkit_back_forward_list_item_get_uri(next)))
    webkit_web_view_go_forward(view);
}

static void press_key(int i) {
  Key *k = &keys[i];
  switch (k->action) {
    case K_SHIFT: if (!layer) { shift = !shift; draw_keyboard(); } return;
    case K_LAYER: layer = !layer; shift = 0; draw_keyboard(); return;
    case K_DEL: send_key(0xff08); return;   // BackSpace
    case K_ENTER: send_key(0xff0d); return; // Return
    case K_HIDE: show_keyboard(0); return;
  }
  char c = k->label[0];
  if (shift && c >= 'a' && c <= 'z') c -= 32;
  if (shift) { shift = 0; draw_keyboard(); }
  send_key((unsigned char)c);  // printable ASCII keysyms equal their codes
}

// ---------------------------------------------------------------- frames

enum { T_NONE, T_UI, T_KEY, T_VIEW, T_HOME };
static int target = T_NONE, target_idx = -1;

// E Ink cannot show more than a few frames a second, so WebKit is asked for
// the next frame only after a pause: it then renders (and spends CPU) at that
// rate instead of as fast as it can. Touch shortens the pause.
#define FRAME_IDLE_MS 300
#define FRAME_TOUCH_MS 80
static guint frame_timer;
static long long interactive_until;
// Shorten a pending idle wait on the first input. Subsequent motion must
// never postpone a frame. Keep feedback fast just after the finger lifts.
static void input_feedback(void) {
  long long now = now_ms();
  interactive_until = now + 400;
  if (!frame_timer) return;
  GSource *timer = g_main_context_find_source_by_id(NULL, frame_timer);
  gint64 deadline = (now + FRAME_TOUCH_MS) * 1000;
  if (timer && g_source_get_ready_time(timer) > deadline)
    g_source_set_ready_time(timer, deadline);
}

static gboolean frame_done(gpointer d) {
  (void)d;
  frame_timer = 0;
  wpe_view_backend_exportable_fdo_dispatch_frame_complete(exportable);
  return G_SOURCE_REMOVE;
}

// First and last differing pixel of a row (compared 4 pixels at a time).
static void diff_span(const uint8_t *a, const uint8_t *b, int bytes, int *lo, int *hi) {
  int l = 0, h = bytes - 16;
  while (l < bytes - 16 && !memcmp(a + l, b + l, 16)) l += 16;
  while (h > l && !memcmp(a + h, b + h, 16)) h -= 16;
  *lo = l / 4; *hi = (h + 16) / 4 - 1;
}

static int covers_keyboard(int y) {
  return kb_visible && !menu_open && y >= LH - KB_H;
}

// Puts canvas rows [y0, y1) together from the page and toolbar buffers and
// presents what changed. Changed rows are grouped into bands (gaps under 24
// rows join a band), and each band is presented only over the columns that
// changed, so a spinner or a small animation refreshes its own patch instead
// of the whole page. The toolbar's pixels are premultiplied: where it is
// clear (around the orientation picker) the page shows through.
static void compose(int y0, int y1) {
  static uint32_t *row;
  static int row_w;
  if (!canvas || !pagebuf || asleep) return;
  if (row_w != LW) { free(row); row = malloc((size_t)LW * 4); row_w = LW; }
  if (y0 < 0) y0 = 0;
  if (y1 > LH) y1 = LH;
  int by0 = -1, by1 = -1, bx0 = LW, bx1 = -1;
  for (int y = y0; y <= y1; y++) {
    int changed = 0, lo = 0, hi = 0;
    if (y < y1 && !covers_keyboard(y)) {
      int py = y - page_top;
      const uint32_t *page = py >= 0 && py < view_h ? pagebuf + (size_t)py * LW : NULL;
      int ux0 = 0, ux1 = LW;
      if (picker_open && y >= BAR) {
        ux0 = y >= pick_y0 && y < pick_y1 ? pick_x0 : 0;
        ux1 = y >= pick_y0 && y < pick_y1 ? pick_x1 : 0;
      }
      if (y < ui_h) {
        const uint32_t *ui = uibuf + (size_t)y * LW;
        for (int x = 0; x < LW; x++) {
          if (x < ux0 || x >= ux1) { row[x] = page ? page[x] : 0xffffffffu; continue; }
          uint32_t u = ui[x], a = u >> 24, b = page ? page[x] : 0xffffffffu;
          if (a == 255) { row[x] = u; continue; }
          if (a == 0) { row[x] = b; continue; }
          uint32_t o = 0xff000000u;
          for (int sh = 0; sh < 24; sh += 8) {
            uint32_t v = ((u >> sh) & 255) + ((b >> sh) & 255) * (255 - a) / 255;
            o |= (v > 255 ? 255 : v) << sh;
          }
          row[x] = o;
        }
      } else if (page) {
        memcpy(row, page, (size_t)LW * 4);
      } else {
        memset(row, 0xff, (size_t)LW * 4);
      }
      uint8_t *dst = (uint8_t *)px_at(0, y);
      if (memcmp(dst, row, (size_t)LW * 4)) {
        diff_span(dst, (const uint8_t *)row, LW * 4, &lo, &hi);
        memcpy(dst + lo * 4, (const uint8_t *)row + lo * 4, (size_t)(hi - lo + 1) * 4);
        changed = 1;
      }
    }
    if (by0 >= 0 && (y == y1 || y - by1 > 24)) {
      present(bx0, by0, bx1 - bx0 + 1, by1 - by0 + 1);
      by0 = -1; bx0 = LW; bx1 = -1;
    }
    if (changed) {
      if (by0 < 0) by0 = y;
      by1 = y;
      if (lo < bx0) bx0 = lo;
      if (hi > bx1) bx1 = hi;
    }
  }
}

// Copies a view's frame into its buffer; returns the changed rows.
static int take_frame(struct wpe_fdo_shm_exported_buffer *buffer, uint32_t *dst_buf,
                      int max_rows, int *lo, int *hi) {
  struct wl_shm_buffer *b = wpe_fdo_shm_exported_buffer_get_shm_buffer(buffer);
  int w = wl_shm_buffer_get_width(b), h = wl_shm_buffer_get_height(b);
  int st = wl_shm_buffer_get_stride(b);
  int rows = h < max_rows ? h : max_rows, cols = (w < LW ? w : LW) * 4;
  *lo = -1; *hi = -1;
  wl_shm_buffer_begin_access(b);
  const uint8_t *p = wl_shm_buffer_get_data(b);
  for (int y = 0; y < rows; y++) {
    uint8_t *dst = (uint8_t *)(dst_buf + (size_t)y * LW);
    const uint8_t *src = p + (size_t)y * st;
    if (memcmp(dst, src, cols)) {
      memcpy(dst, src, cols);
      if (*lo < 0) *lo = y;
      *hi = y;
    }
  }
  wl_shm_buffer_end_access(b);
  return *lo >= 0;
}

static void on_shm(void *data, struct wpe_fdo_shm_exported_buffer *buffer) {
  (void)data;
  int lo, hi;
  if (!native_home && take_frame(buffer, pagebuf, view_h, &lo, &hi))
    compose(page_top + lo, page_top + hi + 1);
  wpe_view_backend_exportable_fdo_dispatch_release_shm_exported_buffer(exportable, buffer);
  if (!frames++) printf("%lld first frame\n", now_ms());
  if (!frame_timer)
    frame_timer = g_timeout_add((target != T_NONE || now_ms() < interactive_until)
                                    ? FRAME_TOUCH_MS : FRAME_IDLE_MS,
                                frame_done, NULL);
}

static gboolean ui_frame_done(gpointer d) {
  (void)d;
  wpe_view_backend_exportable_fdo_dispatch_frame_complete(ui_exp);
  return G_SOURCE_REMOVE;
}

static void on_ui_shm(void *data, struct wpe_fdo_shm_exported_buffer *buffer) {
  (void)data;
  int lo, hi;
  static int ui_frames;
  if (!ui_frames++) printf("%lld toolbar first frame\n", now_ms());
  if (ui_h && take_frame(buffer, uibuf, ui_h, &lo, &hi)) compose(lo, hi + 1);
  wpe_view_backend_exportable_fdo_dispatch_release_shm_exported_buffer(ui_exp, buffer);
  g_timeout_add(FRAME_TOUCH_MS, ui_frame_done, NULL);
}

static const struct wpe_view_backend_exportable_fdo_client ui_client = {
    .export_shm_buffer = on_ui_shm,
};

static const struct wpe_view_backend_exportable_fdo_client client = {
    .export_shm_buffer = on_shm,
};

// ---------------------------------------------------------------- touch

static void send_touch_to(struct wpe_view_backend *b, enum wpe_input_touch_event_type t,
                          int x, int y) {
  static struct wpe_input_touch_event_raw pt;
  pt.type = t;
  pt.time = (uint32_t)now_ms();
  pt.id = 0;
  pt.x = x;
  pt.y = y;
  struct wpe_input_touch_event ev = {&pt, 1, t, 0, pt.time, 0};
  wpe_view_backend_dispatch_touch_event(b, &ev);
}

static void send_touch(enum wpe_input_touch_event_type t, int x, int y) {
  send_touch_to(vb, t, x, y);
}

// Ignore a focus result if the reader has already scrolled, navigated or
// touched a different control. Avoid a web-process round trip on swipes.
static guint focus_generation, focus_timer, focus_retries;
static gboolean check_focus(gpointer d);
static int tap_x, tap_y, dragged;
static void cancel_focus(void) {
  focus_generation++;
  focus_retries = 0;
  if (focus_timer) { g_source_remove(focus_timer); focus_timer = 0; }
}

static void on_focus(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  if (!v) return;
  if (GPOINTER_TO_UINT(d) == focus_generation && !kb_visible) {
    if (jsc_value_to_boolean(v)) show_keyboard(1);
    // WebKit may still be dispatching the tap when the first query runs.
    else if (!focus_retries++) focus_timer = g_timeout_add(350, check_focus, d);
  }
  g_object_unref(v);
}

// After a tap on the page: open the keyboard if a text field has focus.
static gboolean check_focus(gpointer d) {
  focus_timer = 0;
  webkit_web_view_evaluate_javascript(view,
      "(()=>{let e=document.activeElement;"
      "while(e&&e.shadowRoot&&e.shadowRoot.activeElement)e=e.shadowRoot.activeElement;"
      "return !!e&&(e.isContentEditable||e.tagName=='TEXTAREA'||(e.tagName=='INPUT'&&"
      "!/^(button|submit|checkbox|radio|range|color|file|image|reset|hidden)$/.test(e.type)))})()",
      -1, "kosurf", NULL, NULL, on_focus, d);
  return G_SOURCE_REMOVE;
}

static int key_hit(int x, int y) {
  for (int i = 0; i < nkeys; i++)
    if (x >= keys[i].x && x < keys[i].x + keys[i].w && y >= keys[i].y &&
        y < keys[i].y + keys[i].h)
      return i;
  return -1;
}

static void touch_down(int x, int y) {
  cancel_focus();
  tap_x = x; tap_y = y; dragged = 0;
  input_feedback();
  if (ek.interaction) ek.interaction(1, now_ms());
  if (menu_open || y < ui_h) {
    target = T_UI;
    send_touch_to(ui_vb, wpe_input_touch_event_type_down, x, y);
  } else if (kb_visible && y >= LH - KB_H) {
    target = T_KEY;
    target_idx = key_hit(x, y);
    if (target_idx >= 0) draw_key(target_idx, 1);
  } else {
    if (native_home) { target = T_HOME; return; }
    target = T_VIEW;
    send_touch(wpe_input_touch_event_type_down, x, y - page_top);
  }
}

static int clamp_view_y(int y) {
  if (y < page_top) return 0;
  if (y >= page_top + view_h) return view_h - 1;
  return y - page_top;
}

static int clamp_ui_y(int y) {
  return y < 0 ? 0 : y >= ui_h ? ui_h - 1 : y;
}

static void touch_move(int x, int y) {
  if (abs(x - tap_x) > 24 || abs(y - tap_y) > 24) dragged = 1;
  if (target == T_VIEW) send_touch(wpe_input_touch_event_type_motion, x, clamp_view_y(y));
  else if (target == T_UI)
    send_touch_to(ui_vb, wpe_input_touch_event_type_motion, x, clamp_ui_y(y));
}

static void set_fullscreen(int on);

static void touch_up(int x, int y) {
  input_feedback();
  if (ek.interaction) ek.interaction(0, now_ms());
  if (target == T_HOME && native_home) {
    if (abs(y - tap_y) > 90) home_event(0, 0, y < tap_y ? 1 : -1);
    else if (!dragged && abs(x - tap_x) <= 24 && abs(y - tap_y) <= 24) {
      if (fullscreen && tap_y < LH * 15 / 100) set_fullscreen(0);
      else home_event(tap_x, tap_y - page_top, 0);
    }
  } else if (target == T_VIEW) {
    send_touch(wpe_input_touch_event_type_up, x, clamp_view_y(y));
    int tap = !dragged && abs(x - tap_x) <= 24 && abs(y - tap_y) <= 24;
    // In full screen, a tap along the top brings the toolbar back.
    if (tap && fullscreen && tap_y < LH * 15 / 100) set_fullscreen(0);
    else if (tap && !kb_visible)
      focus_timer = g_timeout_add(180, check_focus, GUINT_TO_POINTER(focus_generation));
  } else if (target == T_UI) {
    send_touch_to(ui_vb, wpe_input_touch_event_type_up, x, clamp_ui_y(y));
  } else if (target == T_KEY && target_idx >= 0) {
    int i = target_idx;
    draw_key(i, 0);
    if (key_hit(x, y) == i) press_key(i);
  }
  target = T_NONE;
}

// evdev: one finger (slot 0). Touch units go to panel pixels (swap and
// mirror as KOReader knows the device), then to the reader's orientation.
static int touch_fd = -1, keys_fd = -1;
static int slot, down, was_down, raw_x, raw_y;
static int tmin_x, tmin_y, tw = 1, th = 1, swap_xy, mirror_x, mirror_y;

static void map_touch(int *x, int *y) {
  double fx = raw_x - tmin_x, fy = raw_y - tmin_y, w = tw, h = th;
  if (swap_xy) { double t = fx; fx = fy; fy = t; t = w; w = h; h = t; }
  if (mirror_x) fx = w - 1 - fx;
  if (mirror_y) fy = h - 1 - fy;
  int px = (int)(fx * PW / w), py = (int)(fy * PH / h);
  switch (rotation) {
    case 90: *x = py; *y = PW - 1 - px; break;
    case 180: *x = PW - 1 - px; *y = PH - 1 - py; break;
    case 270: *x = PH - 1 - py; *y = px; break;
    default: *x = px; *y = py;
  }
}

static gboolean on_touch(gint fd, GIOCondition c, gpointer d) {
  (void)c; (void)d;
  struct input_event ev[64];
  ssize_t n = read(fd, ev, sizeof ev);
  for (int i = 0; i < (int)(n / (ssize_t)sizeof ev[0]); i++) {
    struct input_event *e = &ev[i];
    if (e->type == EV_ABS) {
      if (e->code == ABS_MT_SLOT) slot = e->value;
      else if (slot == 0 && e->code == ABS_MT_TRACKING_ID) down = e->value >= 0;
      else if (slot == 0 && e->code == ABS_MT_POSITION_X) raw_x = e->value;
      else if (slot == 0 && e->code == ABS_MT_POSITION_Y) raw_y = e->value;
    } else if (e->type == EV_KEY && e->code == BTN_TOUCH) {
      down = e->value != 0;
    } else if (e->type == EV_SYN && e->code == SYN_REPORT) {
      if (asleep) { was_down = 0; continue; }
      int x, y;
      map_touch(&x, &y);
      if (down && !was_down) touch_down(x, y);
      else if (down) touch_move(x, y);
      else if (was_down) touch_up(x, y);
      was_down = down;
    }
  }
  return G_SOURCE_CONTINUE;
}

// Page-turn buttons scroll by a screen. The power button is the launcher's:
// it puts the Kobo to sleep with KOSurf open (see on_sleep).
static void sensor_reported(int raw);

static gboolean on_keys(gint fd, GIOCondition c, gpointer d) {
  (void)c; (void)d;
  struct input_event ev[16];
  ssize_t n = read(fd, ev, sizeof ev);
  for (int i = 0; i < (int)(n / (ssize_t)sizeof ev[0]); i++) {
    if (fd == keys_fd && ev[i].type == EV_MSC && ev[i].code == MSC_RAW) {
      sensor_reported(ev[i].value);
      continue;
    }
    if (ev[i].type != EV_KEY || ev[i].value != 1 || asleep) continue;
    int code = ev[i].code;
    input_feedback();
    if (menu_open) {
      continue;
    } else if (native_home) {
      if (code == KEY_PAGEDOWN || code == 194 || code == KEY_F24) home_event(0, 0, 1);
      else if (code == KEY_PAGEUP || code == 193 || code == KEY_F23) home_event(0, 0, -1);
    } else if (code == KEY_PAGEDOWN || code == 194 || code == KEY_F24) send_key(0xff56);
    else if (code == KEY_PAGEUP || code == 193 || code == KEY_F23) send_key(0xff55);
  }
  return G_SOURCE_CONTINUE;
}

static int has_bit(const unsigned long *bits, int bit) {
  return (bits[bit / (8 * sizeof(long))] >> (bit % (8 * sizeof(long)))) & 1;
}

static void open_input(void) {
  DIR *dir = opendir("/dev/input");
  struct dirent *ent;
  while (dir && (ent = readdir(dir))) {
    if (strncmp(ent->d_name, "event", 5)) continue;
    char path[300];
    snprintf(path, sizeof path, "/dev/input/%s", ent->d_name);
    int fd = open(path, O_RDONLY | O_NONBLOCK | O_CLOEXEC);
    if (fd < 0) continue;
    unsigned long abs[ABS_CNT / (8 * sizeof(long)) + 1] = {0};
    unsigned long key[KEY_CNT / (8 * sizeof(long)) + 1] = {0};
    char name[64] = "";
    ioctl(fd, EVIOCGNAME(sizeof name), name);
    ioctl(fd, EVIOCGBIT(EV_ABS, sizeof abs), abs);
    ioctl(fd, EVIOCGBIT(EV_KEY, sizeof key), key);
    if (touch_fd < 0 && has_bit(abs, ABS_MT_POSITION_X)) {
      struct input_absinfo ax, ay;
      ioctl(fd, EVIOCGABS(ABS_MT_POSITION_X), &ax);
      ioctl(fd, EVIOCGABS(ABS_MT_POSITION_Y), &ay);
      tmin_x = ax.minimum; tw = ax.maximum - ax.minimum + 1;
      tmin_y = ay.minimum; th = ay.maximum - ay.minimum + 1;
      swap_xy = (tw > th) != (PW > PH);
      const char *q = getenv("KOSURF_TOUCH");
      if (q && strstr(q, "noswap")) swap_xy = 0;
      else if (q && strstr(q, "swap")) swap_xy = 1;
      mirror_x = q && strstr(q, "mirror-x");
      mirror_y = q && strstr(q, "mirror-y");
      ioctl(fd, EVIOCGRAB, 1);
      touch_fd = fd;
      g_unix_fd_add(fd, G_IO_IN, on_touch, NULL);
      printf("touch: %s %dx%d swap=%d mirror=%d,%d\n", name, tw, th, swap_xy,
             mirror_x, mirror_y);
    } else if (keys_fd < 0 && (has_bit(key, KEY_PAGEDOWN) || has_bit(key, KEY_F23) ||
                               has_bit(key, KEY_F24) || !strcmp(name, "gpio-keys"))) {
      // The page buttons (F23/F24 on the Libra Colour); the tilt sensor
      // reports through the same device.
      ioctl(fd, EVIOCGRAB, 1);
      keys_fd = fd;
      g_unix_fd_add(fd, G_IO_IN, on_keys, NULL);
    } else {
      close(fd);
    }
  }
  if (dir) closedir(dir);
}

// ---------------------------------------------------------------- setup

static gboolean tick(gpointer d) {
  (void)d;
  // Asleep, the panel must be left alone: a refresh still running when the
  // Kobo suspends makes its display controller refuse to sleep.
  if (ek.tick && !asleep) ek.tick(now_ms());
  return G_SOURCE_CONTINUE;
}

// The canvas and both views' buffers, sized for the current rotation.
static void alloc_canvas(void) {
  int land = rotation == 90 || rotation == 270;
  LW = land ? PH : PW;
  LH = land ? PW : PH;
  if (canvas && canvas != (uint32_t *)fb) free(canvas);
  canvas = rotation || fb_stride != PW * 4 ? calloc((size_t)LW * LH, 4) : (uint32_t *)fb;
  free(pagebuf);
  free(uibuf);
  pagebuf = malloc((size_t)LW * LH * 4);
  memset(pagebuf, 0xff, (size_t)LW * LH * 4);
  uibuf = calloc((size_t)LW * LH, 4);  // clear until the toolbar draws
}

static void open_screen(void) {
  if (selftest) {
    fb = calloc(1, (size_t)fb_stride * PH);
    alloc_canvas();
    return;
  }
  fb_fd = open("/dev/fb0", O_RDWR | O_CLOEXEC);
  struct fb_var_screeninfo var;
  struct fb_fix_screeninfo fix;
  if (fb_fd < 0 || ioctl(fb_fd, FBIOGET_VSCREENINFO, &var) ||
      ioctl(fb_fd, FBIOGET_FSCREENINFO, &fix)) {
    perror("fb0");
    exit(5);
  }
  if (var.xres != PW || var.yres != PH || var.bits_per_pixel != 32) {
    fprintf(stderr, "unexpected framebuffer %ux%u@%u\n", var.xres, var.yres,
            var.bits_per_pixel);
    exit(5);
  }
  fb_stride = fix.line_length;
  uint8_t *map = mmap(NULL, fix.smem_len, PROT_READ | PROT_WRITE, MAP_SHARED, fb_fd, 0);
  if (map == MAP_FAILED) { perror("mmap"); exit(5); }
  fb = map + (size_t)var.yoffset * fb_stride + (size_t)var.xoffset * 4;
  alloc_canvas();

  void *lib = dlopen(ENGINE_DIR "/libkosurf-eink.so", RTLD_NOW);
  if (lib) {
    ek.open = dlsym(lib, "kosurf_eink_open");
    ek.damage = dlsym(lib, "kosurf_eink_damage");
    ek.interaction = dlsym(lib, "kosurf_eink_interaction");
    ek.tick = dlsym(lib, "kosurf_eink_tick");
    ek.clean = dlsym(lib, "kosurf_eink_clean");
    ek.close = dlsym(lib, "kosurf_eink_close");
    if (!ek.open || ek.open(fb_fd) < 0) {
      fprintf(stderr, "E Ink library did not open\n");
      memset(&ek, 0, sizeof ek);
    }
  } else {
    fprintf(stderr, "no E Ink library: %s\n", dlerror());
  }
}

static void goodbye(void) {
  if (selftest || !fb) return;
  fill(0, 0, LW, LH, 255);
  text_centered(bold, 44, 0, LH / 2 - 40, LW, 80, "Closing KOSurf", 0, 255);
  present(0, 0, LW, LH);
  if (ek.clean) {
    ek.clean(1);
    ek.close();
  }
}

// The note the KOReader plugin reads when KOSurf closes: why, and the page.
// The address KOSurf reopens on after sleep, as KOReader keeps it in its
// settings: the page's address with its query and fragment, unless they
// may carry sign-in secrets (a sign-in, verification or callback page, a
// parameter named like a code or token, a fragment holding values), which
// leaves the address without them. Nothing with a user name or password in
// it, and nothing but web pages.
// Whether a query may carry sign-in data, judged conservatively: any
// parameter named like a secret (after decoding the name), any name that
// does not decode, and any long value (assertions and tokens are long).
static gboolean query_may_hold_secrets(const char *query) {
  static const char *secret_name =
      "(?i)(code|token|secret|auth|session|sid|key|pass|otp|nonce|state|sig|"
      "ticket|mail|jwt|bearer|credential|saml|assert|response|grant|access|"
      "refresh|login|user)";
  g_auto(GStrv) params = g_regex_split_simple("[&;]", query, 0, 0);
  for (int i = 0; params[i]; i++) {
    const char *eq = strchr(params[i], '=');
    g_autofree char *raw = eq ? g_strndup(params[i], eq - params[i]) : g_strdup(params[i]);
    for (char *c = raw; *c; c++) if (*c == '+') *c = ' ';
    g_autofree char *name = g_uri_unescape_string(raw, NULL);
    if (!name || g_regex_match_simple(secret_name, name, 0, 0) ||
        (eq && strlen(eq + 1) > 128))
      return TRUE;
  }
  return FALSE;
}

static char *resume_address(const char *uri) {
  if (!uri || strlen(uri) > 2048 || strpbrk(uri, "\r\n") ||
      !(g_str_has_prefix(uri, "https://") || g_str_has_prefix(uri, "http://")))
    return NULL;
  g_autoptr(GUri) u = g_uri_parse(uri, G_URI_FLAGS_ENCODED, NULL);
  if (!u || g_uri_get_userinfo(u) || !g_uri_get_host(u)) return NULL;
  const char *query = g_uri_get_query(u), *fragment = g_uri_get_fragment(u);
  size_t base = strcspn(uri, "?#");
  if (!query && !fragment) return g_strdup(uri);
  static const char *auth_path =
      "(?i)(log-?in|log-?out|sign-?in|sign-?up|oauth|/auth|callback|verify|"
      "magic|challenge|/sso|saml|password|reset|confirm|token|acs)";
  g_autofree char *head = g_strndup(uri, base);
  if (g_regex_match_simple(auth_path, g_uri_get_path(u), 0, 0) ||
      (query && query_may_hold_secrets(query)) ||
      (fragment && strpbrk(fragment, "=&")))
    return g_steal_pointer(&head);
  return g_strdup(uri);
}

// The resume address, checked by --self-test.
static int resume_failures;

static int check_resume_addresses(void) {
  g_autofree char *long_value = g_strnfill(200, 'x');
  g_autofree char *long_uri = g_strdup_printf("https://example.com/p?q=%s", long_value);
  const struct { const char *in, *out; } cases[] = {
    {"https://example.com/wiki/Page", "https://example.com/wiki/Page"},
    {"https://example.com/search?q=kobo+browser#top", "https://example.com/search?q=kobo+browser#top"},
    {"https://example.com/a?SAMLResponse=PHNhbWxwOlJlc3BvbnNl", "https://example.com/a"},
    {"https://example.com/a?%53AMLResponse=PHNhbWxw", "https://example.com/a"},
    {"https://example.com/a?RelayState=abc&page=2", "https://example.com/a"},
    {"https://example.com/a?%73ession=1", "https://example.com/a"},
    {"https://example.com/a?bad%ZZname=1", NULL},  // GLib refuses the address
    {"https://idp.example.com/saml2/acs?page=1", "https://idp.example.com/saml2/acs"},
    {"https://example.com/cb?code=abc", "https://example.com/cb"},
    {"https://example.com/p#access_token=abc", "https://example.com/p"},
    {long_uri, "https://example.com/p"},
    {"https://user:pw@example.com/", NULL},
    {"file:///etc/passwd", NULL},
  };
  int failed = 0;
  for (size_t i = 0; i < G_N_ELEMENTS(cases); i++) {
    g_autofree char *got = resume_address(cases[i].in);
    if (g_strcmp0(got, cases[i].out)) {
      failed++;
      printf("self-test resume address FAIL %s -> %s\n", cases[i].in, got ? got : "(none)");
    }
  }
  printf("self-test resume addresses: %d of %d right\n",
         (int)G_N_ELEMENTS(cases) - failed, (int)G_N_ELEMENTS(cases));
  return failed;
}

static void write_handoff(void) {
  char path[512], tmp[520];
  snprintf(path, sizeof path, "%s/handoff", home);
  snprintf(tmp, sizeof tmp, "%s.new", path);
  FILE *f = fopen(tmp, "w");
  if (!f) return;
  const char *uri = view ? webkit_web_view_get_uri(view) : NULL;
  fprintf(f, "reason=%s\n", quit_reason);
  g_autofree char *resume = (!artifact_mode || is_artifact_url(uri)) ? resume_address(uri) : NULL;
  if (resume) fprintf(f, "url=%s\n", resume);
  if (fclose(f) == 0) rename(tmp, path);
}

// Claude's artifact viewer often fails its first load in this browser and
// succeeds when its own Try again button is pressed; reloading the page does
// not help. So while the error shows, press that button, at most twice.
#define RETRY_PRESSES 2
#define RETRY_CHECKS 30           // one every 2 s, counted again after a press
static unsigned retry_presses;

static void stop_retrying(void) {
  g_clear_pointer(&retry_uri, g_free);
  if (retry_timer) {
    g_source_remove(retry_timer);
    retry_timer = 0;
  }
}

static void retry_result(GObject *object, GAsyncResult *result, gpointer data) {
  (void)data;
  WebKitWebView *page = WEBKIT_WEB_VIEW(object);
  g_autoptr(JSCValue) pressed = webkit_web_view_evaluate_javascript_finish(page, result, NULL);
  if (switching || !retry_uri || g_strcmp0(retry_uri, webkit_web_view_get_uri(page)) ||
      !pressed || !jsc_value_is_boolean(pressed) || !jsc_value_to_boolean(pressed)) return;
  retry_presses++;
  retry_checks = 0;
  fprintf(stderr, "artifact: pressed Try again after a load error (%u of %d)\n",
          retry_presses, RETRY_PRESSES);
  if (retry_presses >= RETRY_PRESSES) stop_retrying();
}

static gboolean check_artifact_error(gpointer data) {
  (void)data;
  if (switching || !retry_uri || g_strcmp0(retry_uri, webkit_web_view_get_uri(view)) ||
      retry_checks++ >= RETRY_CHECKS) {
    retry_timer = 0;
    g_clear_pointer(&retry_uri, g_free);
    return G_SOURCE_REMOVE;
  }

  // Runs in an isolated world: it reads the page's text and presses only the
  // Try again button that sits with Claude's own load error.
  static const char script[] =
      "(() => {"
      " const text = document.body?.innerText;"
      " if (!text) return false;"
      " const lines = text.split('\\n').map(line => line.trim());"
      " if (!lines.some(line => /^Couldn['\\u2019]t load artifact[.]?$/.test(line)))"
      "  return false;"
      " const button = [...document.querySelectorAll('button')]"
      "  .find(b => b.textContent.trim() === 'Try again' && !b.disabled);"
      " if (!button) return false;"
      " button.click();"
      " return true;"
      "})()";
  webkit_web_view_evaluate_javascript(view, script, -1, "kosurf-artifact", NULL,
                                      NULL, retry_result, NULL);
  return G_SOURCE_CONTINUE;
}

// ---------------------------------------------------------------- toolbar
//
// ui/toolbar.html asks for actions by setting its title to
// "kosurf:<n>:<command>[:<argument>]" (ui/bridge.js); <n> changes on every
// request and the argument is URI-encoded. The browser sends its state back
// in the page's URL fragment, which the page reads on "hashchange". The same
// protocol as the Chromium build (chromium/shell/toolbar.h).

static char *ui_state;        // the fragment last sent
static int ui_ready;
static char *article_script;  // ui/article.js
static int article_on;
static const char *orientation_mode = "auto";
static int sensed = -1;       // rotation the tilt sensor last reported
static int pending_sensed = -1;
static guint settle_timer;

static void save_setting(const char *name, const char *value) {
  g_autofree char *path = g_build_filename(home, name, NULL);
  g_file_set_contents(path, value, -1, NULL);
}

static char *read_setting(const char *name) {
  g_autofree char *path = g_build_filename(home, name, NULL);
  char *value = NULL;
  if (!g_file_get_contents(path, &value, NULL, NULL)) return NULL;
  return g_strstrip(value);
}

// Article mode applies to web pages, artifacts and the demo articles, not
// to KOSurf's own pages.
static int article_applies(const char *uri) {
  return uri &&
      (g_str_has_prefix(uri, "https://") || g_str_has_prefix(uri, "http://") ||
       g_str_has_prefix(uri, "file://" ENGINE_DIR "/articles/"));
}

// ui/article.js goes into each page as a user script in KOSurf's isolated
// world, with the reader's choice at the time. An artifact's content is in a
// frame from another site, which only a user script can reach: there the
// script goes into every frame and the artifact viewer's own page is left
// as it is.
//
// Switching later reaches every frame through a message handler that exists
// only in that isolated world: each frame asks KOSurf for the setting, with
// what it shows now, and gets the answer when the setting changes. Pages
// can neither see the handler nor send on it, so no page can switch a frame,
// and nothing passes through the page that it could read or copy.
static WebKitUserContentManager *page_content;
static WebKitUserScript *article_user_script;
static GPtrArray *article_waiting;  // WebKitScriptMessageReply, one per frame
static JSCContext *article_values;   // for the replies' values
#define ARTICLE_WAITING_MAX 256

static void install_article_script(void) {
  if (!article_script || !page_content) return;
  // Artifacts, and the self-test's nested frames.
  gboolean all_frames = artifact_mode || selftest;
  if (article_user_script) {
    webkit_user_content_manager_remove_script(page_content, article_user_script);
    g_clear_pointer(&article_user_script, webkit_user_script_unref);
  }
  g_autofree char *js = g_strdup_printf(
      "%s\n;(() => {\n"
      "  const frames = %s;\n"
      "  const ok = /^https?:$/.test(location.protocol) ||\n"
      "      location.href.startsWith('file://" ENGINE_DIR "/articles/');\n"
      "  const own = ok && (!frames || window !== top);\n"
      "  let shown = %s;\n"
      "  if (shown && own) window.kosurfArticle(true);\n"
      "  const handler = window.webkit && webkit.messageHandlers &&\n"
      "      webkit.messageHandlers.kosurfArticle;\n"
      "  if (!handler) return;\n"
      "  (async () => {\n"
      "    for (;;) {\n"
      "      let on;\n"
      "      try { on = await handler.postMessage(shown); } catch (e) { return; }\n"
      "      if (on === 'again') { if (shown && own) window.kosurfArticle(true); continue; }\n"
      "      if (!!on !== shown) { shown = !!on; if (own) window.kosurfArticle(shown); }\n"
      "    }\n"
      "  })();\n"
      "})();",
      article_script, all_frames ? "true" : "false", article_on ? "true" : "false");
  article_user_script = webkit_user_script_new_for_world(js,
      all_frames ? WEBKIT_USER_CONTENT_INJECT_ALL_FRAMES : WEBKIT_USER_CONTENT_INJECT_TOP_FRAME,
      WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_END, "kosurf-article", NULL, NULL);
  webkit_user_content_manager_add_script(page_content, article_user_script);
}

static void article_reply(WebKitScriptMessageReply *reply, gboolean again) {
  JSCValue *v = again ? jsc_value_new_string(article_values, "again")
                      : jsc_value_new_boolean(article_values, article_on);
  webkit_script_message_reply_return_value(reply, v);
  g_object_unref(v);
}

// Answers every waiting frame: with the setting, or "again" to apply it
// once more over content that arrived late.
static void article_tell_frames(gboolean again) {
  if (!article_waiting) return;
  g_autoptr(GPtrArray) waiting = article_waiting;
  article_waiting = g_ptr_array_new_with_free_func((GDestroyNotify)webkit_script_message_reply_unref);
  for (guint i = 0; i < waiting->len; i++) article_reply(waiting->pdata[i], again);
}

static gboolean on_article_message(WebKitUserContentManager *m, JSCValue *shown,
                                   WebKitScriptMessageReply *reply, gpointer d) {
  (void)m; (void)d;
  if (jsc_value_to_boolean(shown) != !!article_on) {
    article_reply(reply, FALSE);
    return TRUE;
  }
  if (article_waiting->len >= ARTICLE_WAITING_MAX) {  // mostly frames long gone
    webkit_script_message_reply_return_error_message(article_waiting->pdata[0], "dropped");
    g_ptr_array_remove_index(article_waiting, 0);
  }
  g_ptr_array_add(article_waiting, webkit_script_message_reply_ref(reply));
  return TRUE;
}

static void open_article_channel(WebKitUserContentManager *content) {
  article_values = jsc_context_new();
  article_waiting = g_ptr_array_new_with_free_func((GDestroyNotify)webkit_script_message_reply_unref);
  g_signal_connect(content, "script-message-with-reply-received::kosurfArticle",
                   G_CALLBACK(on_article_message), NULL);
  webkit_user_content_manager_register_script_message_handler_with_reply(
      content, "kosurfArticle", "kosurf-article");
}

static void apply_article(int on) {
  if (!article_script || !article_applies(webkit_web_view_get_uri(view))) return;
  install_article_script();  // for pages and frames that load from now on
  article_tell_frames(FALSE);
  printf("article: %s\n", on ? "on" : "off");
}

static void add_param(GString *s, const char *key, const char *value) {
  g_autofree char *v = g_uri_escape_string(value ? value : "", NULL, FALSE);
  g_string_append_printf(s, "%s%s=%s", s->len ? "&" : "", key, v);
}

static void ui_update(void) {
  if (!ui_view || !view) return;
  const char *uri = webkit_web_view_get_uri(view);
  WebKitBackForwardList *history = webkit_web_view_get_back_forward_list(view);
  GString *s = g_string_new(NULL);
  if (browser) add_param(s, "saved", !ks_place(browser, 3, uri, NULL) ? "na" :
                         ks_place(browser, 0, uri, NULL) ? "yes" : "no");
  add_param(s, "title", native_home ? "KOSurf" : page_stopped ? "Page stopped. Tap Reload." : webkit_web_view_get_title(view));
  add_param(s, "url", native_home ? "" : uri);
  add_param(s, "back", webkit_back_forward_list_get_back_item(history) || artifact_requested ? "1" : "0");
  add_param(s, "forward", webkit_back_forward_list_get_forward_item(history) ? "1" : "0");
  if (picker_open) add_param(s, "picker", "1");
  add_param(s, "loading", loading ? "1" : "0");
  add_param(s, "menu", menu_open ? "1" : "0");
  add_param(s, "orientation", orientation_mode);
  add_param(s, "article", !article_script || !article_applies(uri) ? "na" : article_on ? "on" : "off");
  if (ui_state && !strcmp(ui_state, s->str)) {
    g_string_free(s, TRUE);
    return;
  }
  g_free(ui_state);
  ui_state = g_string_free(s, FALSE);
  if (!ui_ready) return;  // sent when the toolbar has loaded
  // Only unreserved characters and %-escapes: safe in a quoted string.
  g_autofree char *js = g_strdup_printf("location.hash='%s'", ui_state);
  webkit_web_view_evaluate_javascript(ui_view, js, -1, NULL, NULL, NULL, NULL, NULL);
}

static void relayout(void) {
  page_top = fullscreen ? 0 : BAR;
  view_h = LH - page_top - (kb_visible ? KB_H : 0);
  ui_h = menu_open ? LH : fullscreen ? 0 : BAR;
  wpe_view_backend_dispatch_set_size(vb, LW / SCALE, view_h / SCALE);
  if (ui_vb && ui_h) wpe_view_backend_dispatch_set_size(ui_vb, LW, ui_h);
  if (native_home) draw_home();
}

static gboolean measure_picker(gpointer d);

static void picker_measured(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  g_autofree char *s = v ? jsc_value_to_string(v) : NULL;
  if (v) g_object_unref(v);
  int x0, y0, x1, y1;
  if (!picker_open) return;
  if (!s || sscanf(s, "%d,%d,%d,%d", &x0, &y0, &x1, &y1) != 4 || x1 <= x0) {
    g_timeout_add(200, measure_picker, NULL);  // the page has not shown it yet
    return;
  }
  pick_x0 = MAX(x0 - 4, 0); pick_y0 = MAX(y0 - 24, BAR);  // with its pointer
  pick_x1 = MIN(x1 + 4, LW); pick_y1 = MIN(y1 + 4, LH);
  compose(BAR, LH);
}

static gboolean measure_picker(gpointer d) {
  (void)d;
  if (picker_open)
    webkit_web_view_evaluate_javascript(ui_view,
        "(()=>{const p=document.querySelector('.popover');"
        "if(!p)return '';const b=p.getBoundingClientRect();"
        "return [b.left,b.top,b.right,b.bottom].map(Math.round).join(',')})()",
        -1, NULL, NULL, NULL, picker_measured, NULL);
  return G_SOURCE_REMOVE;
}

static void set_menu(int open, int picker) {
  picker = open && picker;
  if (menu_open == open && picker_open == picker) return;
  menu_open = open;
  picker_open = picker;
  pick_x0 = pick_y0 = pick_x1 = pick_y1 = 0;
  if (picker) g_timeout_add(150, measure_picker, NULL);
  // Clear below the bar until the menu draws: the page shows meanwhile.
  if (open) memset(uibuf + (size_t)BAR * LW, 0, (size_t)(LH - BAR) * LW * 4);
  relayout();
  ui_update();
  if (!open) {
    compose(0, LH);
    if (kb_visible) draw_keyboard();
    if (ek.clean) ek.clean(0);  // leave no ghost of the menu
  }
}

void set_fullscreen(int on) {
  // Full screen is for reading; it never hides a keyboard in use.
  if (on && kb_visible) show_keyboard(0);
  if (fullscreen == on) return;
  fullscreen = on;
  menu_open = picker_open = 0;
  relayout();
  ui_update();
  compose(0, LH);
}

// Turns the screen: new buffers, both views resized, one clean refresh.
static void set_rotation(int r) {
  if (r == rotation) return;
  rotation = r;
  if (kb_visible) { kb_visible = 0; cancel_focus(); }
  alloc_canvas();
  relayout();
  if (picker_open) {  // the picker moves with the screen: measure it again
    pick_x0 = pick_y0 = pick_x1 = pick_y1 = 0;
    g_timeout_add(150, measure_picker, NULL);
  }
  fill(0, 0, LW, LH, 255);
  present(0, 0, LW, LH);
  if (ek.clean) ek.clean(1);
  if (native_home) compose(0, LH);
  printf("rotation %d\n", rotation);
}

// Which way up to show: Auto follows the sensor; Portrait and Landscape
// follow it only between the two ways up of that orientation.
static int choose_rotation(void) {
  int land = rotation == 90 || rotation == 270;
  int sland = sensed == 90 || sensed == 270;
  if (!strcmp(orientation_mode, "portrait"))
    return sensed >= 0 && !sland ? sensed : land ? 0 : rotation;
  if (!strcmp(orientation_mode, "landscape"))
    return sensed >= 0 && sland ? sensed : land ? rotation : 90;
  return sensed >= 0 ? sensed : rotation;
}

static gboolean sensor_settled(gpointer d) {
  (void)d;
  settle_timer = 0;
  sensed = pending_sensed;
  set_rotation(choose_rotation());
  return G_SOURCE_REMOVE;
}

// The tilt sensor reports through the buttons' device as EV_MSC/MSC_RAW, one
// value per way up (the NTX boards' codes). The page turns against the
// device. It can report a few ways up while the Kobo turns: wait until it
// settles, as a rotation costs a full E Ink flash.
void sensor_reported(int raw) {
  if (asleep) return;
  int r = raw == 0x18 ? 0 : raw == 0x19 ? 270 : raw == 0x17 ? 180 : raw == 0x1a ? 90 : -1;
  if (r < 0) return;
  pending_sensed = r;
  if (settle_timer) g_source_remove(settle_timer);
  settle_timer = g_timeout_add(400, sensor_settled, NULL);
}

static const char *orientation_named(const char *name) {
  static const char *const modes[] = {"auto", "portrait", "landscape"};
  for (size_t i = 0; name && i < G_N_ELEMENTS(modes); i++)
    if (!strcmp(name, modes[i])) return modes[i];
  return NULL;
}

// The local start document is only a navigation entry. No web content
// receives the profile, the hit map, or a bridge into the bookmark store.
static void home_label(int x, int y, int width, int size, int heavy, int gray, const char *label) {
  text(heavy ? bold : face, size, x, y, label, gray, 255, x + width);
}

static void draw_home(void) {
  uint32_t *saved_canvas = canvas;
  canvas = pagebuf;
  ks_draw(browser, pagebuf, LW, view_h, home_label);
  canvas = saved_canvas;
}

static void show_home(void) {
  if (!browser) return;
  cancel_focus();
  if (kb_visible) show_keyboard(0);
  native_home = 1;
  ks_reset(browser);
  draw_home();
  compose(0, LH);
}

static void home_event(int x, int y, int turn) {
  switch (ks_event(browser, x, y, turn)) {
    case 1: {
      const char *dest = ks_destination(browser);
      if (dest && !switch_browser(dest)) webkit_web_view_load_uri(view, dest);
      return;
    }
    case 2:
      if (fullscreen) set_fullscreen(0);
      webkit_web_view_evaluate_javascript(ui_view, "document.getElementById('page').click()",
                                          -1, NULL, NULL, NULL, NULL, NULL);
      return;
    default:
      draw_home();
      compose(page_top, LH);
  }
}

static gboolean remember_visit(gpointer unused) {
  (void)unused;
  visit_timer = 0;
  if (!native_home && committed && !loading && !switching && !page_stopped)
    ks_place(browser, 1, webkit_web_view_get_uri(view), webkit_web_view_get_title(view));
  return G_SOURCE_REMOVE;
}

static void schedule_visit(void) {
  if (visit_timer) g_source_remove(visit_timer);
  visit_timer = 0;
  if (browser && !native_home && committed && !loading && !switching)
    visit_timer = g_timeout_add(600, remember_visit, NULL);
}

static void ui_command(const char *command, const char *argument) {
  if (browser && !strcmp(command, "bookmark")) {
    int ok = ks_place(browser, 2, webkit_web_view_get_uri(view), webkit_web_view_get_title(view));
    if (!ok) webkit_web_view_evaluate_javascript(ui_view,
        "document.querySelector('#bookmark span').textContent='Could not save changes'",
        -1, NULL, NULL, NULL, NULL, NULL);
    ui_update();
    return;
  }
  if (!strcmp(command, "menu")) {
    set_menu(strcmp(argument, "close") != 0, !strcmp(argument, "orientation"));
    return;
  }
  set_menu(0, 0);  // every other command also closes the menu
  if (!strcmp(command, "back")) {
    go_back();
  } else if (!strcmp(command, "forward")) {
    go_forward();
  } else if (!strcmp(command, "reload")) {
    g_clear_pointer(&retry_uri, g_free);
    page_stopped = 0;
    webkit_web_view_reload(view);
  } else if (!strcmp(command, "stop")) {
    webkit_web_view_stop_loading(view);
  } else if (!strcmp(command, "go")) {
    if (*argument) go_to(argument);
  } else if (!strcmp(command, "library")) {
    if (native_home) show_home();
    else if (!switch_browser(start_page)) webkit_web_view_load_uri(view, start_page);
  } else if (!strcmp(command, "fullscreen")) {
    set_fullscreen(1);
  } else if (!strcmp(command, "orientation")) {
    const char *mode = orientation_named(argument);
    if (mode) {
      orientation_mode = mode;
      save_setting("orientation", mode);
      set_rotation(choose_rotation());
    }
  } else if (!strcmp(command, "article")) {
    article_on = !strcmp(argument, "on");
    save_setting("article", article_on ? "on" : "off");
    apply_article(article_on);
  } else if (!strcmp(command, "clean")) {
    if (ek.clean) ek.clean(1);
  } else if (!strcmp(command, "exit")) {
    g_main_loop_quit(loop);
  }
  ui_update();
}

static void on_ui_title(GObject *o, GParamSpec *p, gpointer d) {
  (void)p; (void)d;
  static char *last;
  const char *title = webkit_web_view_get_title(WEBKIT_WEB_VIEW(o));
  if (!title || strncmp(title, "kosurf:", 7)) return;
  g_auto(GStrv) part = g_strsplit(title + 7, ":", 3);
  if (!part[0] || !*part[0] || !part[1] || !*part[1]) return;
  if (last && !strcmp(last, part[0])) return;  // the same request again
  g_free(last);
  last = g_strdup(part[0]);
  g_autofree char *argument = part[2] ? g_uri_unescape_string(part[2], NULL) : NULL;
  ui_command(part[1], argument ? argument : "");
}

static void on_ui_load(WebKitWebView *v, WebKitLoadEvent ev, gpointer d) {
  (void)v; (void)d;
  if (ev != WEBKIT_LOAD_FINISHED) return;
  ui_ready = 1;
  g_clear_pointer(&ui_state, g_free);
  ui_update();
}

// The toolbar page never leaves itself.
static gboolean on_ui_policy(WebKitWebView *v, WebKitPolicyDecision *decision,
                             WebKitPolicyDecisionType type, gpointer d) {
  (void)v; (void)d;
  if (type != WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION &&
      type != WEBKIT_POLICY_DECISION_TYPE_NEW_WINDOW_ACTION) return FALSE;
  WebKitNavigationAction *a = webkit_navigation_policy_decision_get_navigation_action(
      WEBKIT_NAVIGATION_POLICY_DECISION(decision));
  const char *uri = webkit_uri_request_get_uri(webkit_navigation_action_get_request(a));
  if (type == WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION &&
      g_str_has_prefix(uri, "file://" ENGINE_DIR "/ui/toolbar.html"))
    webkit_policy_decision_use(decision);
  else
    webkit_policy_decision_ignore(decision);
  return TRUE;
}

static void on_ui_crash(WebKitWebView *v, WebKitWebProcessTerminationReason r, gpointer d) {
  (void)d;
  if (r == WEBKIT_WEB_PROCESS_TERMINATED_BY_API) return;
  printf("%lld toolbar process ended, reloading it\n", now_ms());
  ui_ready = 0;
  webkit_web_view_reload(v);
}

static void on_load(WebKitWebView *v, WebKitLoadEvent ev, gpointer d) {
  (void)d;
  const char *uri = webkit_web_view_get_uri(v);
  if (switching) return;
  if (switch_browser(uri)) return;
  if (ev == WEBKIT_LOAD_STARTED) committed = 0;
  if (ev == WEBKIT_LOAD_COMMITTED) {
    committed = 1;
    if (!g_strcmp0(uri, start_page)) { if (!native_home) show_home(); }
    else native_home = 0;
    if (artifact_mode && !is_artifact_url(uri)) {
      webkit_web_view_stop_loading(v);
      return;
    }
    if (!artifact_requested) remember_library(uri);
    if (artifact_mode && !artifact_committed && retry_uri && !g_strcmp0(retry_uri, uri))
      retry_timer = g_timeout_add(2000, check_artifact_error, NULL);
    if (artifact_mode) artifact_committed = TRUE;
  }
  if (ev == WEBKIT_LOAD_STARTED) { cancel_focus(); page_stopped = 0; }
  loading = ev != WEBKIT_LOAD_FINISHED;
  schedule_visit();
  if (ev == WEBKIT_LOAD_STARTED || ev == WEBKIT_LOAD_FINISHED) {
    printf("%lld load %s\n", now_ms(), loading ? "started" : "finished");
  }
  // Once everything has loaded, set it again over what arrived late.
  if (ev == WEBKIT_LOAD_FINISHED && article_on && article_script &&
      article_applies(webkit_web_view_get_uri(view)))
    article_tell_frames(TRUE);
  ui_update();
}

static gboolean on_load_failed(WebKitWebView *v, WebKitLoadEvent event,
                               const char *uri, GError *error, gpointer data) {
  (void)v; (void)event; (void)error; (void)data;
  committed = 0;
  return switch_browser(uri);
}

static WebKitWebView *on_create(WebKitWebView *v, WebKitNavigationAction *a, gpointer d) {
  (void)d;
  // One page at a time: open new windows in this view.
  WebKitURIRequest *request = webkit_navigation_action_get_request(a);
  const char *uri = webkit_uri_request_get_uri(request);
  if (!switch_browser(uri) && (!artifact_mode || is_artifact_url(uri)))
    webkit_web_view_load_request(v, request);
  return NULL;
}

static void on_crash(WebKitWebView *v, WebKitWebProcessTerminationReason r, gpointer d) {
  (void)d;
  if (r == WEBKIT_WEB_PROCESS_TERMINATED_BY_API) return;
  printf("%lld web process ended (%s), waiting for manual reload\n", now_ms(),
         r == WEBKIT_WEB_PROCESS_EXCEEDED_MEMORY_LIMIT ? "memory" : "crash");
  // A restart loop can exhaust RAM and interrupt sign-in repeatedly.
  cancel_focus();
  page_stopped = 1;
  loading = 0;
  if (selftest) g_main_loop_quit(loop);
  else ui_update();
}

static void on_uri(GObject *o, GParamSpec *p, gpointer d) {
  (void)p; (void)d;
  const char *uri = webkit_web_view_get_uri(WEBKIT_WEB_VIEW(o));
  if (switch_browser(uri)) return;
  schedule_visit();
  if (!artifact_requested) remember_library(uri);
  if (retry_uri && g_strcmp0(retry_uri, uri)) g_clear_pointer(&retry_uri, g_free);
  ui_update();
}

static void on_title(GObject *o, GParamSpec *p, gpointer d) {
  (void)o; (void)p; (void)d;
  schedule_visit();
  ui_update();
}

static gboolean on_signal(gpointer d) {
  (void)d;
  g_main_loop_quit(loop);
  return G_SOURCE_REMOVE;
}

// The launcher (kosurf-wpe-power, as root) puts the Kobo to sleep: SIGWINCH
// before it suspends, SIGUSR2 once the power button has woken it. Asleep,
// the screen shows only this, so no page is left on display, and touches,
// buttons and the tilt sensor are ignored. The page keeps its place and is
// drawn again on waking.
static gboolean on_sleep(gpointer d) {
  (void)d;
  if (asleep || !canvas) return G_SOURCE_CONTINUE;
  asleep = 1;
  target = T_NONE;
  fill(0, 0, LW, LH, 255);
  int cy = LH / 2;
  text_centered(bold, 56, 0, cy - 70, LW, 80, "Sleeping", 0, 255);
  text_centered(face, 30, 0, cy + 10, LW, 50, "Press the power button to wake", 0x55, 255);
  text_centered(bold, 26, 0, LH - 120, LW, 50, "KOSurf", 0x88, 255);
  present(0, 0, LW, LH);
  if (ek.clean) ek.clean(1);
  printf("asleep\n");
  fflush(stdout);
  return G_SOURCE_CONTINUE;
}

static gboolean on_wake(gpointer d) {
  (void)d;
  if (!asleep) return G_SOURCE_CONTINUE;
  asleep = 0;
  compose(0, LH);
  if (kb_visible && !menu_open) draw_keyboard();
  if (ek.clean) ek.clean(1);
  printf("awake\n");
  fflush(stdout);
  return G_SOURCE_CONTINUE;
}

// Keep the filter attached for the entire lifetime of a compatibility view.
#define ARTIFACT_TOP "^https://claude\\\\.ai(:443)?/artifact/[^?#]"
#define ARTIFACT_ALLOW_ORIGIN(origin) \
    "{\"trigger\":{\"url-filter\":\"" origin "\"," \
      "\"top-url-filter-is-case-sensitive\":true,\"if-top-url\":[\"" ARTIFACT_TOP "\"]}," \
      "\"action\":{\"type\":\"ignore-previous-rules\"}},"
static const char artifact_rules[] =
    "[{\"trigger\":{\"url-filter\":\".*\"},\"action\":{\"type\":\"block\"}},"
    ARTIFACT_ALLOW_ORIGIN("^https://claude\\\\.ai(:443)?/")
    ARTIFACT_ALLOW_ORIGIN("^https://claudeusercontent\\\\.com(:443)?/")
    ARTIFACT_ALLOW_ORIGIN("^https://[a-z0-9.-]+\\\\.claudeusercontent\\\\.com(:443)?/")
    "{\"trigger\":{\"url-filter\":\".*\",\"resource-type\":[\"top-document\"]},"
      "\"action\":{\"type\":\"block\"}},"
    "{\"trigger\":{\"url-filter\":\"" ARTIFACT_TOP "\","
      "\"url-filter-is-case-sensitive\":true,\"resource-type\":[\"top-document\"]},"
      "\"action\":{\"type\":\"ignore-previous-rules\"}}]";

typedef struct {
  GMainLoop *loop;
  WebKitUserContentFilter *filter;
} ArtifactFilterLoad;

static void artifact_filter_saved(GObject *source, GAsyncResult *result, gpointer data) {
  ArtifactFilterLoad *load = data;
  load->filter = webkit_user_content_filter_store_save_finish(
      WEBKIT_USER_CONTENT_FILTER_STORE(source), result, NULL);
  g_main_loop_quit(load->loop);
}

static gboolean install_artifact_filter(WebKitUserContentManager *manager,
                                        WebKitSettings *settings) {
  // These workers can outlive the document the URL rules are anchored to.
  WebKitFeatureList *features = webkit_settings_get_all_features();
  gboolean service_workers_disabled = FALSE;
  for (gsize i = 0; i < webkit_feature_list_get_length(features); i++) {
    WebKitFeature *feature = webkit_feature_list_get(features, i);
    const char *id = webkit_feature_get_identifier(feature);
    if (!strcmp(id, "ServiceWorkers") || !strcmp(id, "SharedWorker")) {
      webkit_settings_set_feature_enabled(settings, feature, FALSE);
      if (!strcmp(id, "ServiceWorkers"))
        service_workers_disabled = !webkit_settings_get_feature_enabled(settings, feature);
    }
  }
  webkit_feature_list_unref(features);
  if (!service_workers_disabled) return FALSE;

  g_autofree char *path = g_build_filename(home, "cache", "content-filters", NULL);
  if (g_mkdir_with_parents(path, 0700) < 0) return FALSE;
  g_autoptr(WebKitUserContentFilterStore) store = webkit_user_content_filter_store_new(path);
  g_autoptr(GBytes) bytes = g_bytes_new_static(artifact_rules, sizeof artifact_rules - 1);
  ArtifactFilterLoad load = {g_main_loop_new(NULL, FALSE), NULL};
  webkit_user_content_filter_store_save(store, "artifact-compat", bytes, NULL,
                                        artifact_filter_saved, &load);
  g_main_loop_run(load.loop);
  g_main_loop_unref(load.loop);
  if (!load.filter) return FALSE;
  webkit_user_content_manager_add_filter(manager, load.filter);
  webkit_user_content_filter_unref(load.filter);
  return TRUE;
}

static const char *artifact_resource_category(const char *uri) {
  g_autoptr(GUri) parsed = artifact_parse_https(uri);
  if (!parsed) return "other";
  const char *host = g_uri_get_host(parsed);
  if (!g_ascii_strcasecmp(host, "claude.ai")) return "claude.ai";
  g_autofree char *lower = g_ascii_strdown(host, -1);
  if (!strcmp(lower, "claudeusercontent.com") ||
      g_str_has_suffix(lower, ".claudeusercontent.com")) return "claudeusercontent.com";
  return "other";
}

static void artifact_resource_failed(WebKitWebResource *resource, GError *error,
                                     gpointer data) {
  (void)data;
  printf("artifact resource %s failed (%d)\n",
         artifact_resource_category(webkit_web_resource_get_uri(resource)), error->code);
}

static void artifact_resource_finished(WebKitWebResource *resource, gpointer data) {
  (void)data;
  WebKitURIResponse *response = webkit_web_resource_get_response(resource);
  if (!response) return;
  guint status = webkit_uri_response_get_status_code(response);
  if (status >= 400)
    printf("artifact resource %s HTTP %u\n",
           artifact_resource_category(webkit_web_resource_get_uri(resource)), status);
}

static void artifact_resource_started(WebKitWebView *v, WebKitWebResource *resource,
                                      WebKitURIRequest *request, gpointer data) {
  (void)v; (void)request; (void)data;
  g_signal_connect(resource, "failed", G_CALLBACK(artifact_resource_failed), NULL);
  g_signal_connect(resource, "finished", G_CALLBACK(artifact_resource_finished), NULL);
}

// Cookies, site data and the cache live in the saved profile, so a sign-in
// lasts from one session to the next.
static WebKitNetworkSession *open_session(void) {
  char data[512], cache[512], cookies[560];
  snprintf(data, sizeof data, "%s/data", home);
  snprintf(cache, sizeof cache, "%s/cache", home);
  snprintf(cookies, sizeof cookies, "%s/cookies.sqlite", data);
  g_mkdir_with_parents(data, 0700);
  g_mkdir_with_parents(cache, 0700);
  WebKitNetworkSession *s = webkit_network_session_new(data, cache);
  webkit_cookie_manager_set_persistent_storage(
      webkit_network_session_get_cookie_manager(s), cookies,
      WEBKIT_COOKIE_PERSISTENT_STORAGE_SQLITE);
  return s;
}

// The Kobo has under 1 GB of memory and no swap. One page process at a time:
// no back-forward cache (it keeps each previous site's process alive), a
// smaller memory cache, and WebKit told to free caches and collect garbage
// well before memory runs out.
static WebKitWebContext *open_context(void) {
  WebKitMemoryPressureSettings *net = webkit_memory_pressure_settings_new();
  webkit_memory_pressure_settings_set_memory_limit(net, 128);
  webkit_network_session_set_memory_pressure_settings(net);
  webkit_memory_pressure_settings_free(net);
  WebKitMemoryPressureSettings *web = webkit_memory_pressure_settings_new();
  webkit_memory_pressure_settings_set_memory_limit(web, 384);  // MB
  // Strict first: each threshold must stay below the strict one.
  webkit_memory_pressure_settings_set_strict_threshold(web, 0.75);
  webkit_memory_pressure_settings_set_conservative_threshold(web, 0.5);
  WebKitWebContext *c = WEBKIT_WEB_CONTEXT(g_object_new(WEBKIT_TYPE_WEB_CONTEXT,
      "memory-pressure-settings", web, NULL));
  webkit_memory_pressure_settings_free(web);
  webkit_web_context_set_cache_model(c, WEBKIT_CACHE_MODEL_DOCUMENT_BROWSER);
  return c;
}

// ---------------------------------------------------------------- self test

static int st_step, st_passed, st_wait;
static void st_tap_at(int x, int y) {
  touch_down(x, y);
  touch_up(x, y);
}

static int find_key(const char *label) {
  for (int i = 0; i < nkeys; i++)
    if (!strcmp(keys[i].label, label)) return i;
  return -1;
}

static void st_report(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  char *s = v ? jsc_value_to_string(v) : g_strdup("(no result)");
  st_passed = !strcmp(s, "{\"value\":\"abcD\",\"clicked\":\"clicked\",\"touches\":2}");
  if (v) g_object_unref(v);
  printf("self-test page state: %s\n", s);
  g_free(s);
}

// Article mode in nested frames: the middle frame's own script tries to
// switch the frame below (through the handler, old-style messages and the
// function); nothing may change. Then KOSurf switches it on and off, and
// both frames must follow.
static char *st_frames[3];  // frame states: after the attempts, on, off
static int st_frames_ok;

static void st_frames_read(GObject *o, GAsyncResult *r, gpointer slot) {
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  st_frames[GPOINTER_TO_INT(slot)] = v ? jsc_value_to_string(v) : g_strdup("?");
  if (v) g_object_unref(v);
}

static void st_frames_ask(int slot) {
  webkit_web_view_evaluate_javascript(view,
      "['a','b','channel','function'].map(k => k + '=' + (window.frameState || {})[k]).join(' ')", -1,
                                      NULL, NULL, NULL, st_frames_read, GINT_TO_POINTER(slot));
}

// One self-test tick of the frame test; FALSE when it is over. Ticks are
// 1.5 s apart, and pages load slowly under emulation.
static gboolean st_frames_step(int tick) {
  switch (tick) {
    case 8: st_frames_ask(0); break;
    case 9: article_on = 1; apply_article(1); break;
    case 13: st_frames_ask(1); break;
    case 14: article_on = 0; apply_article(0); break;
    case 18: st_frames_ask(2); break;
    case 19: {
      static const char *want[3] = {
        "a=false b=false channel=undefined function=undefined",
        "a=true b=true channel=undefined function=undefined",
        "a=false b=false channel=undefined function=undefined"};
      static const char *when[3] = {"after the page's attempts", "switched on", "switched off"};
      st_frames_ok = 1;
      for (int i = 0; i < 3; i++) {
        int same = !g_strcmp0(st_frames[i], want[i]);
        if (!same) st_frames_ok = 0;
        printf("self-test frames %s: %s%s\n", when[i], st_frames[i] ? st_frames[i] : "(none)",
               same ? "" : " WRONG");
      }
      return FALSE;
    }
  }
  return TRUE;
}

static gboolean st_next(gpointer d) {
  (void)d;
  // CSS (x, y) on the test page -> logical pixels.
#define TAP_CSS(cx, cy) st_tap_at((cx) * SCALE, (cy) * SCALE + BAR)
  const char *typed[] = {"a", "b", "c", "Shift", "d", "@", "Delete"};
  int step = st_step++;
  if (step == 0) {
    TAP_CSS(250, 120);  // the text field
  } else if (step == 1) {
    if (!kb_visible && st_wait++ < 3) { st_step--; return G_SOURCE_CONTINUE; }
    printf("self-test keyboard after tapping field: %s\n", kb_visible ? "shown" : "hidden");
  } else if (step >= 2 && step < 2 + (int)G_N_ELEMENTS(typed)) {
    int k = find_key(typed[step - 2]);
    if (k >= 0) st_tap_at(keys[k].x + keys[k].w / 2, keys[k].y + keys[k].h / 2);
  } else if (step == 2 + (int)G_N_ELEMENTS(typed)) {
    TAP_CSS(200, 230);  // the button
  } else if (step == 3 + (int)G_N_ELEMENTS(typed)) {
    webkit_web_view_evaluate_javascript(view,
        "JSON.stringify({value:document.querySelector('input').value,"
        "clicked:document.title,touches:window.touchCount|0})",
        -1, NULL, NULL, NULL, st_report, NULL);
  } else if (step == 4 + (int)G_N_ELEMENTS(typed)) {
    char path[512];
    snprintf(path, sizeof path, "%s/self-test.pgm", home);
    FILE *f = fopen(path, "wb");
    if (f) {  // the panel as the reader sees it after turning the Kobo
      fprintf(f, "P5\n%d %d\n255\n", PW, PH);
      for (int i = 0; i < PW * PH; i++) fputc(fb[(size_t)i * 4 + 1], f);
      fclose(f);
    }
    article_on = 0;
    webkit_web_view_load_uri(view, "file://" ENGINE_DIR "/articles/test/top.html");
  } else if (!st_frames_step(step - 5 - (int)G_N_ELEMENTS(typed))) {
    g_main_loop_quit(loop);
    return G_SOURCE_REMOVE;
  }
  return G_SOURCE_CONTINUE;
}

static void dump_panel(const char *name) {
  g_autofree char *path = g_strdup_printf("%s/%s.pgm", home, name);
  FILE *f = fopen(path, "wb");
  if (!f) return;
  fprintf(f, "P5\n%d %d\n255\n", PW, PH);
  for (int i = 0; i < PW * PH; i++) fputc(fb[(size_t)i * 4 + 1], f);
  fclose(f);
  printf("ui-test: %s\n", name);
}

// Article mode's channel must exist in KOSurf's world only, never the page's.
static void ui_test_channel(GObject *o, GAsyncResult *r, gpointer world) {
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  g_autofree char *s = v ? jsc_value_to_string(v) : NULL;
  if (v) g_object_unref(v);
  printf("ui-test: article channel in %s world: %s\n", (const char *)world, s ? s : "?");
}

// Whether the page took Article mode (article.js marks the root element).
static void ui_test_article_marked(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  JSCValue *v = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o), r, NULL);
  g_autofree char *s = v ? jsc_value_to_string(v) : NULL;
  if (v) g_object_unref(v);
  printf("ui-test: page in Article mode: %s\n", s ? s : "?");
}

static gboolean ui_test_article_mark(gpointer d) {
  (void)d;
  webkit_web_view_evaluate_javascript(view,
      "String(document.documentElement.hasAttribute('data-kosurf-article'))",
      -1, NULL, NULL, NULL, ui_test_article_marked, NULL);
  return G_SOURCE_REMOVE;
}

// --ui-test [address]: the toolbar, its menu and the orientation picker,
// each saved as the panel shows it, then Article mode on and off.
static gboolean ui_test_step(gpointer d) {
  (void)d;
  static int step, waited;
  // Wait for both pages (slow under emulation), then let them draw.
  if (step == 0 && (loading || !ui_ready) && waited++ < 60) return G_SOURCE_CONTINUE;
  switch (step++) {
    case 0: dump_panel("ui-bar"); ui_command("menu", "open"); break;
    case 1: dump_panel("ui-menu"); ui_command("menu", "orientation"); break;
    case 2: dump_panel("ui-picker"); ui_command("menu", "close"); break;
    case 3:
      dump_panel("ui-closed");
      ui_command("article", "on");
      g_timeout_add(3000, ui_test_article_mark, NULL);
      break;
    case 4:
      dump_panel("ui-article");
      ui_command("article", "off");
      for (int w = 0; w < 2; w++)
        webkit_web_view_evaluate_javascript(view,
            "typeof (window.webkit && webkit.messageHandlers && webkit.messageHandlers.kosurfArticle)",
            -1, w ? "kosurf-article" : NULL, NULL, NULL, ui_test_channel, w ? "kosurf" : "page");
      break;
    case 5: ui_command("fullscreen", ""); break;
    case 6: dump_panel("ui-fullscreen"); set_fullscreen(0); break;
    case 7: kill(getpid(), SIGWINCH); break;  // as the launcher does
    case 8: dump_panel("ui-asleep"); kill(getpid(), SIGUSR2); break;
    case 9: dump_panel("ui-awake"); break;
    default:
      printf("ui-test: state %s\n", ui_state ? ui_state : "(none)");
      g_main_loop_quit(loop);
      return G_SOURCE_REMOVE;
  }
  return G_SOURCE_CONTINUE;
}

static void on_bench_title(GObject *o, GParamSpec *p, gpointer d) {
  (void)p; (void)d;
  const char *t = webkit_web_view_get_title(WEBKIT_WEB_VIEW(o));
  if (t && !strncmp(t, "result: ", 8)) {
    printf("bench %s\n", t + 8);
    g_main_loop_quit(loop);
  }
}

static void st_loaded(WebKitWebView *v, WebKitLoadEvent ev, gpointer d) {
  (void)v; (void)d;
  static int started;
  if (ev == WEBKIT_LOAD_FINISHED && !started++) g_timeout_add(1500, st_next, NULL);
}

// The first page, once the profile is ready.
static const char *first_address;
static gboolean first_direct;

static void start_browsing(void) {
  if (first_direct) webkit_web_view_load_uri(view, first_address);
  else if (first_address && *first_address) go_to(first_address);
  else webkit_web_view_load_uri(view, start_page);
}

// Artifact mode accepts the artifact site's cookies in Claude's pages, and
// they stay in the profile. A normal launch removes them before loading
// anything, so they reach no page outside artifact mode, whatever WebKit
// does with third-party cookies it already has.
static void artifact_cookies_removed(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  webkit_website_data_manager_remove_finish(WEBKIT_WEBSITE_DATA_MANAGER(o), r, NULL);
  start_browsing();
}

static void artifact_cookies_found(GObject *o, GAsyncResult *r, gpointer d) {
  (void)d;
  WebKitWebsiteDataManager *m = WEBKIT_WEBSITE_DATA_MANAGER(o);
  GList *records = webkit_website_data_manager_fetch_finish(m, r, NULL), *artifact = NULL;
  for (GList *l = records; l; l = l->next) {
    const char *name = webkit_website_data_get_name(l->data);
    if (name && (!strcmp(name, "claudeusercontent.com") ||
                 g_str_has_suffix(name, ".claudeusercontent.com")))
      artifact = g_list_prepend(artifact, l->data);
  }
  if (artifact) {
    printf("removing the artifact site's cookies\n");
    webkit_website_data_manager_remove(m, WEBKIT_WEBSITE_DATA_COOKIES, artifact, NULL,
                                       artifact_cookies_removed, NULL);
  } else {
    start_browsing();
  }
  g_list_free(artifact);
  g_list_free_full(records, (GDestroyNotify)webkit_website_data_unref);
}

static void forget_artifact_cookies(WebKitWebsiteDataManager *m) {
  webkit_website_data_manager_fetch(m, WEBKIT_WEBSITE_DATA_COOKIES, NULL,
                                    artifact_cookies_found, NULL);
}

// ---------------------------------------------------------------- main

int main(int argc, char **argv) {
  int bench = argc > 1 && !strcmp(argv[1], "--bench");
  int uitest = argc > 1 && !strcmp(argv[1], "--ui-test");
  selftest = bench || uitest || (argc > 1 && !strcmp(argv[1], "--self-test"));
  gboolean resuming = argc > 1 && !strcmp(argv[1], "--resume");
  g_autofree char *resumed = resuming ? read_switch() : NULL;
  const char *address = resuming ? resumed : argc > 1 ? argv[1] : NULL;
  if (argc > 2 && !strcmp(argv[1], "--ui-test")) address = argv[2];
  setvbuf(stdout, NULL, _IOLBF, 0);
  if (getenv("KOSURF_HOME")) home = getenv("KOSURF_HOME");
  rotation = getenv("KOSURF_ROTATION") ? atoi(getenv("KOSURF_ROTATION")) : 0;
  if (rotation != 90 && rotation != 180 && rotation != 270) rotation = 0;
  // The reader's choices from the menu, kept in the profile.
  g_autofree char *saved_orientation = read_setting("orientation");
  if (orientation_named(saved_orientation)) orientation_mode = orientation_named(saved_orientation);
  g_autofree char *saved_article = read_setting("article");
  article_on = saved_article && !strcmp(saved_article, "on");
  rotation = choose_rotation();
  if (!g_file_get_contents(ENGINE_DIR "/ui/article.js", &article_script, NULL, NULL))
    fprintf(stderr, "no ui/article.js: Article mode is off\n");
  // The Kobo has no GPU: WebKit draws pages with Skia on the CPU and hands
  // them over in shared memory. WebKit's own sandbox needs bubblewrap and
  // user namespaces, which the Kobo kernel lacks; kosurf-wpe-guard confines
  // the whole browser instead.
  setenv("LIBGL_ALWAYS_SOFTWARE", "1", 1);
  setenv("WEBKIT_SKIA_ENABLE_CPU_RENDERING", "1", 1);
  setenv("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS", "1", 1);

  if (FT_Init_FreeType(&ft) ||
      FT_New_Face(ft, "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 0, &face) ||
      FT_New_Face(ft, "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 0, &bold)) {
    fprintf(stderr, "fonts missing\n");
    return 4;
  }
  open_screen();
  view_h = LH - BAR;
  fill(0, 0, LW, LH, 255);
  if (!resuming) {
    present(0, 0, LW, LH);
    if (ek.clean) ek.clean(1);
  }

  if (!wpe_loader_init("libWPEBackend-fdo-1.0.so.1") || !wpe_fdo_initialize_shm()) {
    fprintf(stderr, "WPE backend failed\n");
    return 4;
  }
  exportable = wpe_view_backend_exportable_fdo_create(&client, NULL, LW / SCALE, view_h / SCALE);
  vb = wpe_view_backend_exportable_fdo_get_view_backend(exportable);
  WebKitSettings *s = webkit_settings_new();
  webkit_settings_set_enable_smooth_scrolling(s, FALSE);
  webkit_settings_set_enable_page_cache(s, FALSE);
  webkit_settings_set_enable_write_console_messages_to_stdout(s, selftest);
  g_autoptr(WebKitUserContentManager) content = webkit_user_content_manager_new();
  g_autoptr(WebKitNetworkSession) session = open_session();
  artifact_requested = !selftest && is_artifact_url(address);
  if (artifact_requested) {
    artifact_mode = install_artifact_filter(content, s);
    fprintf(stderr, "artifact compatibility %s\n", artifact_mode ? "enabled" : "unavailable");
    if (artifact_mode) {
      retry_uri = g_strdup(address);
      webkit_cookie_manager_set_accept_policy(webkit_network_session_get_cookie_manager(session),
                                              WEBKIT_COOKIE_POLICY_ACCEPT_ALWAYS);
    }
  }
  WebKitWebContext *context = open_context();
  if (!selftest && !bench && !uitest) {
    browser = ks_open(home);
    browser_cache_start(context, session, home);
  }
  view = WEBKIT_WEB_VIEW(g_object_new(WEBKIT_TYPE_WEB_VIEW,
      "backend", webkit_web_view_backend_new(vb, NULL, NULL), "settings", s,
      "network-session", session, "web-context", context,
      "user-content-manager", content, NULL));
  wpe_view_backend_dispatch_set_device_scale_factor(vb, SCALE);
  wpe_view_backend_add_activity_state(vb, wpe_view_activity_state_visible |
      wpe_view_activity_state_focused | wpe_view_activity_state_in_window);
  g_signal_connect(view, "load-changed", G_CALLBACK(on_load), NULL);
  g_signal_connect(view, "load-failed", G_CALLBACK(on_load_failed), NULL);
  g_signal_connect(view, "create", G_CALLBACK(on_create), NULL);
  g_signal_connect(view, "web-process-terminated", G_CALLBACK(on_crash), NULL);
  g_signal_connect(view, "notify::uri", G_CALLBACK(on_uri), NULL);
  g_signal_connect(view, "notify::title", G_CALLBACK(on_title), NULL);
  page_content = content;
  open_article_channel(content);
  install_article_script();

  // The toolbar: KOSurf's own page, at scale 1, sharing the page's network
  // session (it makes no requests) and web context.
  if (!bench) {
    ui_exp = wpe_view_backend_exportable_fdo_create(&ui_client, NULL, LW, BAR);
    ui_vb = wpe_view_backend_exportable_fdo_get_view_backend(ui_exp);
    WebKitSettings *us = webkit_settings_new();
    webkit_settings_set_enable_smooth_scrolling(us, FALSE);
    webkit_settings_set_allow_file_access_from_file_urls(us, TRUE);  // its fonts
    ui_view = WEBKIT_WEB_VIEW(g_object_new(WEBKIT_TYPE_WEB_VIEW,
        "backend", webkit_web_view_backend_new(ui_vb, NULL, NULL), "settings", us,
        "network-session", session, "web-context", context, NULL));
    WebKitColor clear = {0, 0, 0, 0};
    webkit_web_view_set_background_color(ui_view, &clear);
    wpe_view_backend_add_activity_state(ui_vb, wpe_view_activity_state_visible |
        wpe_view_activity_state_in_window);
    g_signal_connect(ui_view, "notify::title", G_CALLBACK(on_ui_title), NULL);
    g_signal_connect(ui_view, "load-changed", G_CALLBACK(on_ui_load), NULL);
    g_signal_connect(ui_view, "decide-policy", G_CALLBACK(on_ui_policy), NULL);
    g_signal_connect(ui_view, "web-process-terminated", G_CALLBACK(on_ui_crash), NULL);
    webkit_web_view_load_uri(ui_view, "file://" ENGINE_DIR "/ui/toolbar.html");
  }
  if (artifact_mode)
    g_signal_connect(view, "resource-load-started", G_CALLBACK(artifact_resource_started), NULL);

  loop = g_main_loop_new(NULL, FALSE);
  g_unix_signal_add(SIGTERM, on_signal, NULL);
  g_unix_signal_add(SIGINT, on_signal, NULL);
  // JavaScriptCore reserves SIGUSR1 for thread suspension.
  g_unix_signal_add(SIGWINCH, on_sleep, NULL);
  g_unix_signal_add(SIGUSR2, on_wake, NULL);
  g_timeout_add(100, tick, NULL);

  if (bench) {
    g_signal_connect(view, "notify::title", G_CALLBACK(on_bench_title), NULL);
    webkit_web_view_load_uri(view, "file://" ENGINE_DIR "/bench.html");
  } else if (uitest) {
    g_timeout_add(7000, ui_test_step, NULL);
    webkit_web_view_load_uri(view, address && argc > 2 ? argv[2] : start_page);
  } else if (selftest) {
    resume_failures = check_resume_addresses();
    g_signal_connect(view, "load-changed", G_CALLBACK(st_loaded), NULL);
    webkit_web_view_load_uri(view, "file://" ENGINE_DIR "/self-test.html");
  } else {
    open_input();
    if (touch_fd < 0) { fprintf(stderr, "no touch screen\n"); return 6; }
    if (!address || !*address || !strcmp(address, start_page)) show_home();
    first_address = address;
    first_direct = artifact_requested || resumed;
    if (artifact_mode) start_browsing();
    else forget_artifact_cookies(webkit_network_session_get_website_data_manager(session));
  }
  g_main_loop_run(loop);
  if (artifact_mode)
    webkit_cookie_manager_set_accept_policy(webkit_network_session_get_cookie_manager(session),
                                            WEBKIT_COOKIE_POLICY_ACCEPT_NO_THIRD_PARTY);
  if (visit_timer) { g_source_remove(visit_timer); remember_visit(NULL); }
  ks_close(browser);
  browser = NULL;
  if (switching) {
    if (ek.close) ek.close();
    return SWITCH_STATUS;
  }
  if (!selftest) write_handoff();
  goodbye();
  printf("%lld closed (%s) after %d frames\n", now_ms(), quit_reason, frames);
  return selftest && (page_stopped || resume_failures ||
                      (!bench && !uitest && (!st_passed || !st_frames_ok))) ? 7 : 0;
}
