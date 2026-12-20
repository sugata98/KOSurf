// KOSurf on WPE WebKit: the browser for the Kobo Libra Colour, drawn
// straight to the E Ink framebuffer.
//
// Screen, in the reader's orientation (KOSURF_ROTATION, degrees clockwise):
//   toolbar   Close | Back | Reload | address | Keys
//   page      WPE WebKit at device scale 2
//   keyboard  shown on demand, or when a text field takes focus
//
// Runs inside the engine image, started by kosurf-wpe-guard as the browser's
// own user. Touches on the page go to WebKit as touch events; the keyboard
// sends key events. Refreshes go through KOSurf's libkosurf-eink.so.
//
//   kosurf-wpe [address]      browse (default: the start page)
//   kosurf-wpe --self-test    off-screen test with synthetic taps
//   kosurf-wpe --bench        off-screen engine benchmark (bench.html)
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
    default:  // the canvas is the framebuffer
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
  for (; *s; s++) {
    if (FT_Load_Char(f, (unsigned char)*s, FT_LOAD_RENDER)) continue;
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

// Toolbar, laid out across the logical width: the address takes the rest.
enum { B_CLOSE, B_BACK, B_RELOAD, B_URL, B_KEYS, B_COUNT };
static struct { int x, w; const char *label; } bar[B_COUNT] = {
    {0, 150, "Close"}, {0, 130, "Back"}, {0, 160, "Reload"},
    {0, 0, ""},        {0, 130, "Keys"},
};
static int url_editing;
static char url_buf[2048];

static void layout_bar(void) {
  bar[B_URL].w = LW - bar[B_CLOSE].w - bar[B_BACK].w - bar[B_RELOAD].w - bar[B_KEYS].w;
  for (int i = 1; i < B_COUNT; i++) bar[i].x = bar[i - 1].x + bar[i - 1].w;
}

static void draw_bar(void) {
  fill(0, 0, LW, BAR, 255);
  fill(0, BAR - 4, LW, 4, 0);
  for (int i = 0; i < B_COUNT; i++) {
    if (i == B_URL) continue;
    int on = i == B_KEYS && kb_visible;
    if (on) fill(bar[i].x + 8, 14, bar[i].w - 16, BAR - 32, 0);
    text_centered(bold, 32, bar[i].x, 0, bar[i].w, BAR - 4, bar[i].label,
                  on ? 255 : 0, on ? 0 : 255);
  }
  int x = bar[B_URL].x + 6, w = bar[B_URL].w - 12;
  int bg = url_editing ? 255 : 238;
  fill(x, 14, w, BAR - 32, bg);
  frame_rect(x, 14, w, BAR - 32, url_editing ? 4 : 2, url_editing ? 0 : 150);
  char shown[2100];
  const char *uri = view ? webkit_web_view_get_uri(view) : NULL;
  if (url_editing)
    snprintf(shown, sizeof shown, "%s|", url_buf);
  else if (page_stopped)
    snprintf(shown, sizeof shown, "Page stopped. Tap Reload.");
  else if (uri && !strncmp(uri, start_page, strlen(start_page)))
    snprintf(shown, sizeof shown, "%s", loading ? "Loading" : "");
  else
    snprintf(shown, sizeof shown, "%s%s", loading ? "Loading  " : "", uri ? uri : "");
  // Show the end of long text while typing, the start otherwise.
  const char *s = shown;
  while (url_editing && *s && text_width(face, 30, s) > w - 36) s++;
  text(face, 30, x + 18, 14 + (BAR - 32) / 2, s, 0, bg, x + w - 14);
  present(0, 0, LW, BAR);
}

// Keyboard
enum { K_CHAR, K_SHIFT, K_DEL, K_LAYER, K_ENTER };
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

static void add_chars(int *x, int y, const char *chars) {
  for (; *chars; chars++) {
    char l[2] = {*chars, 0};
    add_key(x, y, 10, K_CHAR, l);
  }
}

static void layout_keys(void) {
  nkeys = 0;
  int y = LH - KB_H + 15, x;
  x = 0; add_chars(&x, y, "1234567890");
  y += KEY_ROW_H; x = 0; add_chars(&x, y, layer ? "!#$%&*+=/?" : "qwertyuiop");
  y += KEY_ROW_H; x = LW / 20; add_chars(&x, y, layer ? "()[]{}<>:" : "asdfghjkl");
  y += KEY_ROW_H; x = 0;
  if (layer) add_key(&x, y, 15, K_CHAR, "'");
  else add_key(&x, y, 15, K_SHIFT, "Shift");
  add_chars(&x, y, layer ? ";,\"_~|\\" : "zxcvbnm");
  add_key(&x, y, 15, K_DEL, "Del");
  y += KEY_ROW_H; x = 0;
  add_key(&x, y, 15, K_LAYER, layer ? "abc" : "?123");
  add_key(&x, y, 10, K_CHAR, "@");
  add_key(&x, y, 45, K_CHAR, " ");
  add_key(&x, y, 10, K_CHAR, ".");
  add_key(&x, y, 20, K_ENTER, url_editing ? "Go" : "Enter");
}

static void draw_key(int i, int down) {
  Key *k = &keys[i];
  int lit = down || (k->action == K_SHIFT && shift);
  fill(k->x + 5, k->y + 5, k->w - 10, k->h - 10, lit ? 0 : 255);
  frame_rect(k->x + 5, k->y + 5, k->w - 10, k->h - 10, 2, 90);
  char l[8];
  snprintf(l, sizeof l, "%s", k->label);
  if (k->action == K_CHAR && shift && l[0] >= 'a' && l[0] <= 'z') l[0] -= 32;
  if (!strcmp(l, " ")) snprintf(l, sizeof l, "space");
  text_centered(k->action == K_CHAR && strcmp(l, "space") ? face : bold,
                strlen(l) > 1 ? 30 : 44, k->x, k->y, k->w, k->h, l,
                lit ? 255 : 0, lit ? 0 : 255);
  present(k->x, k->y, k->w, k->h);
}

static void draw_keyboard(void) {
  layout_keys();
  fill(0, LH - KB_H, LW, KB_H, 215);
  fill(0, LH - KB_H, LW, 3, 0);
  for (int i = 0; i < nkeys; i++) draw_key(i, 0);
  present(0, LH - KB_H, LW, KB_H);
}

static void show_keyboard(int on) {
  if (on == kb_visible) return;
  kb_visible = on;
  view_h = LH - BAR - (on ? KB_H : 0);
  wpe_view_backend_dispatch_set_size(vb, LW / SCALE, view_h / SCALE);
  if (on) {
    draw_keyboard();
    webkit_web_view_evaluate_javascript(view,
        "document.activeElement&&document.activeElement.scrollIntoView&&"
        "document.activeElement.scrollIntoView({block:'center'})",
        -1, "kosurf", NULL, NULL, NULL, NULL);
  } else {
    // A busy page may not redraw for a while: blank the keys now so they
    // don't stay on screen. The page's next frame fills this area in.
    fill(0, LH - KB_H, LW, KB_H, 255);
    present(0, LH - KB_H, LW, KB_H);
  }
  draw_bar();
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

static void press_key(int i) {
  Key *k = &keys[i];
  switch (k->action) {
    case K_SHIFT: shift = !shift; draw_keyboard(); return;
    case K_LAYER: layer = !layer; shift = 0; draw_keyboard(); return;
    case K_DEL:
      if (url_editing) {
        size_t n = strlen(url_buf);
        if (n) url_buf[n - 1] = 0;
        draw_bar();
      } else send_key(0xff08);  // BackSpace
      return;
    case K_ENTER:
      if (url_editing) {
        url_editing = 0;
        show_keyboard(0);
        go_to(url_buf);
        draw_bar();
      } else send_key(0xff0d);  // Return
      return;
  }
  char c = k->label[0];
  if (shift && c >= 'a' && c <= 'z') c -= 32;
  if (shift) { shift = 0; draw_keyboard(); }
  if (url_editing) {
    size_t n = strlen(url_buf);
    if (n + 1 < sizeof url_buf) { url_buf[n] = c; url_buf[n + 1] = 0; }
    draw_bar();
  } else {
    send_key((unsigned char)c);  // printable ASCII keysyms equal their codes
  }
}

// ---------------------------------------------------------------- frames

enum { T_NONE, T_BAR, T_KEY, T_VIEW };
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

static void on_shm(void *data, struct wpe_fdo_shm_exported_buffer *buffer) {
  (void)data;
  struct wl_shm_buffer *b = wpe_fdo_shm_exported_buffer_get_shm_buffer(buffer);
  int w = wl_shm_buffer_get_width(b), h = wl_shm_buffer_get_height(b);
  int st = wl_shm_buffer_get_stride(b);
  int rows = h < view_h ? h : view_h, cols = (w < LW ? w : LW) * 4;
  // Changed rows are grouped into bands (gaps under 24 rows join a band), and
  // each band is presented only over the columns that changed, so a spinner
  // or a small animation refreshes its own patch instead of the whole page.
  int by0 = -1, by1 = -1, bx0 = LW, bx1 = -1;
  wl_shm_buffer_begin_access(b);
  const uint8_t *p = wl_shm_buffer_get_data(b);
  for (int y = 0; y <= rows; y++) {
    int changed = 0, lo = 0, hi = 0;
    if (y < rows) {
      uint8_t *dst = (uint8_t *)px_at(0, BAR + y);
      const uint8_t *src = p + (size_t)y * st;
      if (memcmp(dst, src, cols)) {
        diff_span(dst, src, cols, &lo, &hi);
        memcpy(dst + lo * 4, src + lo * 4, (hi - lo + 1) * 4);
        changed = 1;
      }
    }
    if (by0 >= 0 && (y == rows || y - by1 > 24)) {
      present(bx0, BAR + by0, bx1 - bx0 + 1, by1 - by0 + 1);
      by0 = -1; bx0 = LW; bx1 = -1;
    }
    if (changed) {
      if (by0 < 0) by0 = y;
      by1 = y;
      if (lo < bx0) bx0 = lo;
      if (hi > bx1) bx1 = hi;
    }
  }
  wl_shm_buffer_end_access(b);
  wpe_view_backend_exportable_fdo_dispatch_release_shm_exported_buffer(exportable, buffer);
  if (!frames++) printf("%lld first frame\n", now_ms());
  if (!frame_timer)
    frame_timer = g_timeout_add((target != T_NONE || now_ms() < interactive_until)
                                    ? FRAME_TOUCH_MS : FRAME_IDLE_MS,
                                frame_done, NULL);
}

static const struct wpe_view_backend_exportable_fdo_client client = {
    .export_shm_buffer = on_shm,
};

// ---------------------------------------------------------------- touch

static void send_touch(enum wpe_input_touch_event_type t, int x, int y) {
  static struct wpe_input_touch_event_raw pt;
  pt.type = t;
  pt.time = (uint32_t)now_ms();
  pt.id = 0;
  pt.x = x;
  pt.y = y;
  struct wpe_input_touch_event ev = {&pt, 1, t, 0, pt.time, 0};
  wpe_view_backend_dispatch_touch_event(vb, &ev);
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

static int bar_hit(int x) {
  for (int i = 0; i < B_COUNT; i++)
    if (x >= bar[i].x && x < bar[i].x + bar[i].w) return i;
  return -1;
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
  if (y < BAR) {
    target = T_BAR;
    target_idx = bar_hit(x);
  } else if (kb_visible && y >= LH - KB_H) {
    target = T_KEY;
    target_idx = key_hit(x, y);
    if (target_idx >= 0) draw_key(target_idx, 1);
  } else {
    target = T_VIEW;
    if (url_editing) { url_editing = 0; draw_bar(); draw_keyboard(); }
    send_touch(wpe_input_touch_event_type_down, x, y - BAR);
  }
}

static int clamp_view_y(int y) {
  if (y < BAR) return 0;
  if (y >= BAR + view_h) return view_h - 1;
  return y - BAR;
}

static void touch_move(int x, int y) {
  if (abs(x - tap_x) > 24 || abs(y - tap_y) > 24) dragged = 1;
  if (target == T_VIEW) send_touch(wpe_input_touch_event_type_motion, x, clamp_view_y(y));
}

static void bar_action(int i) {
  switch (i) {
    case B_CLOSE: g_main_loop_quit(loop); break;
    case B_BACK: {
      WebKitBackForwardList *history = webkit_web_view_get_back_forward_list(view);
      WebKitBackForwardListItem *back = webkit_back_forward_list_get_back_item(history);
      if (back) {
        if (!switch_browser(webkit_back_forward_list_item_get_uri(back)))
          webkit_web_view_go_back(view);
      } else if (artifact_requested) {
        switch_browser(artifact_return ? artifact_return : start_page);
      }
      break;
    }
    case B_RELOAD:
      g_clear_pointer(&retry_uri, g_free);
      webkit_web_view_reload(view);
      break;
    case B_URL:
      url_editing = 1;
      url_buf[0] = 0;
      if (!kb_visible) show_keyboard(1); else draw_keyboard();
      draw_bar();
      break;
    case B_KEYS:
      if (kb_visible && url_editing) url_editing = 0;
      show_keyboard(!kb_visible);
      break;
  }
}

static void touch_up(int x, int y) {
  input_feedback();
  if (ek.interaction) ek.interaction(0, now_ms());
  if (target == T_VIEW) {
    send_touch(wpe_input_touch_event_type_up, x, clamp_view_y(y));
    if (!dragged && !kb_visible && abs(x - tap_x) <= 24 && abs(y - tap_y) <= 24)
      focus_timer = g_timeout_add(180, check_focus, GUINT_TO_POINTER(focus_generation));
  } else if (target == T_KEY && target_idx >= 0) {
    int i = target_idx;
    draw_key(i, 0);
    if (key_hit(x, y) == i) press_key(i);
  } else if (target == T_BAR && target_idx >= 0 && bar_hit(x) == target_idx) {
    bar_action(target_idx);
  }
  target = T_NONE;
}

// evdev: one finger (slot 0). Touch units go to panel pixels (swap and
// mirror as KOReader knows the device), then to the reader's orientation.
static int touch_fd = -1, keys_fd = -1, power_fd = -1;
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

// Page-turn buttons scroll by a screen; the power button closes KOSurf so
// KOReader can put the Kobo to sleep (it is not grabbed: the launcher also
// listens, in case the browser stops responding).
static gboolean on_keys(gint fd, GIOCondition c, gpointer d) {
  (void)c; (void)d;
  struct input_event ev[16];
  ssize_t n = read(fd, ev, sizeof ev);
  for (int i = 0; i < (int)(n / (ssize_t)sizeof ev[0]); i++) {
    if (ev[i].type != EV_KEY || ev[i].value != 1) continue;
    int code = ev[i].code;
    input_feedback();
    if (code == KEY_POWER) {
      quit_reason = "sleep";
      g_main_loop_quit(loop);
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
    } else if (keys_fd < 0 && has_bit(key, KEY_PAGEDOWN)) {
      ioctl(fd, EVIOCGRAB, 1);
      keys_fd = fd;
      g_unix_fd_add(fd, G_IO_IN, on_keys, NULL);
    } else if (power_fd < 0 && has_bit(key, KEY_POWER)) {
      power_fd = fd;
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
  if (ek.tick) ek.tick(now_ms());
  return G_SOURCE_CONTINUE;
}

static void open_screen(void) {
  if (rotation == 90 || rotation == 270) { LW = PH; LH = PW; }
  if (selftest) {
    fb = calloc(1, (size_t)fb_stride * PH);
    canvas = rotation ? calloc((size_t)LW * LH, 4) : (uint32_t *)fb;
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
  if (rotation) canvas = calloc((size_t)LW * LH, 4);
  else if (fb_stride == PW * 4) canvas = (uint32_t *)fb;
  else { fprintf(stderr, "unexpected framebuffer stride %d\n", fb_stride); exit(5); }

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
static void write_handoff(void) {
  char path[512], tmp[520];
  snprintf(path, sizeof path, "%s/handoff", home);
  snprintf(tmp, sizeof tmp, "%s.new", path);
  FILE *f = fopen(tmp, "w");
  if (!f) return;
  const char *uri = view ? webkit_web_view_get_uri(view) : NULL;
  fprintf(f, "reason=%s\n", quit_reason);
  // Never copy sign-in query parameters or fragments to KOReader settings.
  if ((!artifact_mode || is_artifact_url(uri)) && uri &&
      (g_str_has_prefix(uri, "https://") || g_str_has_prefix(uri, "http://")) &&
      !strpbrk(uri, "\r\n?#") && !strchr(uri, '@'))
    fprintf(f, "url=%s\n", uri);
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

static void on_load(WebKitWebView *v, WebKitLoadEvent ev, gpointer d) {
  (void)d;
  const char *uri = webkit_web_view_get_uri(v);
  if (switching) return;
  if (switch_browser(uri)) return;
  if (ev == WEBKIT_LOAD_COMMITTED) {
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
  if (ev == WEBKIT_LOAD_STARTED || ev == WEBKIT_LOAD_FINISHED) {
    printf("%lld load %s\n", now_ms(), loading ? "started" : "finished");
    if (!url_editing) draw_bar();
  }
}

static gboolean on_load_failed(WebKitWebView *v, WebKitLoadEvent event,
                               const char *uri, GError *error, gpointer data) {
  (void)v; (void)event; (void)error; (void)data;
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
  else draw_bar();
}

static void on_uri(GObject *o, GParamSpec *p, gpointer d) {
  (void)p; (void)d;
  const char *uri = webkit_web_view_get_uri(WEBKIT_WEB_VIEW(o));
  if (switch_browser(uri)) return;
  if (!artifact_requested) remember_library(uri);
  if (retry_uri && g_strcmp0(retry_uri, uri)) g_clear_pointer(&retry_uri, g_free);
  if (!url_editing) draw_bar();
}

static gboolean on_signal(gpointer d) {
  (void)d;
  g_main_loop_quit(loop);
  return G_SOURCE_REMOVE;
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

static gboolean st_next(gpointer d) {
  (void)d;
  // CSS (x, y) on the test page -> logical pixels.
#define TAP_CSS(cx, cy) st_tap_at((cx) * SCALE, (cy) * SCALE + BAR)
  const char *typed[] = {"a", "b", "c", "Shift", "d", "@", "Del"};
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
  } else {
    char path[512];
    snprintf(path, sizeof path, "%s/self-test.pgm", home);
    FILE *f = fopen(path, "wb");
    if (f) {  // the panel as the reader sees it after turning the Kobo
      fprintf(f, "P5\n%d %d\n255\n", PW, PH);
      for (int i = 0; i < PW * PH; i++) fputc(fb[(size_t)i * 4 + 1], f);
      fclose(f);
    }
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

// ---------------------------------------------------------------- main

int main(int argc, char **argv) {
  int bench = argc > 1 && !strcmp(argv[1], "--bench");
  selftest = bench || (argc > 1 && !strcmp(argv[1], "--self-test"));
  gboolean resuming = argc > 1 && !strcmp(argv[1], "--resume");
  g_autofree char *resumed = resuming ? read_switch() : NULL;
  const char *address = resuming ? resumed : argc > 1 ? argv[1] : NULL;
  setvbuf(stdout, NULL, _IOLBF, 0);
  if (getenv("KOSURF_HOME")) home = getenv("KOSURF_HOME");
  rotation = getenv("KOSURF_ROTATION") ? atoi(getenv("KOSURF_ROTATION")) : 0;
  if (rotation != 90 && rotation != 180 && rotation != 270) rotation = 0;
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
  layout_bar();
  view_h = LH - BAR;
  fill(0, 0, LW, LH, 255);
  draw_bar();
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
  view = WEBKIT_WEB_VIEW(g_object_new(WEBKIT_TYPE_WEB_VIEW,
      "backend", webkit_web_view_backend_new(vb, NULL, NULL), "settings", s,
      "network-session", session, "web-context", open_context(),
      "user-content-manager", content, NULL));
  wpe_view_backend_dispatch_set_device_scale_factor(vb, SCALE);
  wpe_view_backend_add_activity_state(vb, wpe_view_activity_state_visible |
      wpe_view_activity_state_focused | wpe_view_activity_state_in_window);
  g_signal_connect(view, "load-changed", G_CALLBACK(on_load), NULL);
  g_signal_connect(view, "load-failed", G_CALLBACK(on_load_failed), NULL);
  g_signal_connect(view, "create", G_CALLBACK(on_create), NULL);
  g_signal_connect(view, "web-process-terminated", G_CALLBACK(on_crash), NULL);
  g_signal_connect(view, "notify::uri", G_CALLBACK(on_uri), NULL);
  if (artifact_mode)
    g_signal_connect(view, "resource-load-started", G_CALLBACK(artifact_resource_started), NULL);

  loop = g_main_loop_new(NULL, FALSE);
  g_unix_signal_add(SIGTERM, on_signal, NULL);
  g_unix_signal_add(SIGINT, on_signal, NULL);
  g_timeout_add(100, tick, NULL);

  if (bench) {
    g_signal_connect(view, "notify::title", G_CALLBACK(on_bench_title), NULL);
    webkit_web_view_load_uri(view, "file://" ENGINE_DIR "/bench.html");
  } else if (selftest) {
    g_signal_connect(view, "load-changed", G_CALLBACK(st_loaded), NULL);
    webkit_web_view_load_uri(view, "file://" ENGINE_DIR "/self-test.html");
  } else {
    open_input();
    if (touch_fd < 0) { fprintf(stderr, "no touch screen\n"); return 6; }
    if (artifact_requested || resumed) webkit_web_view_load_uri(view, address);
    else if (address && *address) go_to(address);
    else webkit_web_view_load_uri(view, start_page);
  }
  g_main_loop_run(loop);
  if (artifact_mode)
    webkit_cookie_manager_set_accept_policy(webkit_network_session_get_cookie_manager(session),
                                            WEBKIT_COOKIE_POLICY_ACCEPT_NO_THIRD_PARTY);
  if (switching) {
    if (ek.close) ek.close();
    return SWITCH_STATUS;
  }
  if (!selftest) write_handoff();
  goodbye();
  printf("%lld closed (%s) after %d frames\n", now_ms(), quit_reason, frames);
  return selftest && (page_stopped || (!bench && !st_passed)) ? 7 : 0;
}
