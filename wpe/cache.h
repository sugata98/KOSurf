#ifndef KOSURF_CACHE_H
#define KOSURF_CACHE_H

#include <stdint.h>
#include <sys/statvfs.h>

extern uint32_t kosurf_cache_policy(uint32_t constrained, uint64_t available_disk_bytes,
                                    uint64_t seconds_since_trim);

enum {
  CACHE_LOW_MEMORY = 1,
  CACHE_TRIM_DISK = 2,
};

typedef struct {
  WebKitWebContext *context;
  WebKitWebsiteDataManager *manager;
  char *cache_dir;
  guint source;
  gint64 last_trim;
  gboolean constrained;
  gboolean clearing;
} BrowserCache;

static void browser_cache_free(gpointer data) {
  BrowserCache *cache = data;
  if (cache->source)
    g_source_remove(cache->source);
  g_object_unref(cache->manager);
  g_free(cache->cache_dir);
  g_free(cache);
}

static void browser_cache_cleared(GObject *manager, GAsyncResult *result, gpointer data) {
  BrowserCache *cache = data;
  g_autoptr(GError) error = NULL;
  if (!webkit_website_data_manager_clear_finish(WEBKIT_WEBSITE_DATA_MANAGER(manager),
                                                result, &error))
    g_warning("WebKit disk cache clear failed: %s", error ? error->message : "unknown error");
  cache->clearing = FALSE;
  g_object_unref(cache->context);
}

static gboolean browser_cache_check(gpointer data) {
  BrowserCache *cache = data;
  struct statvfs stats;
  uint64_t available = UINT64_MAX;
  if (statvfs(cache->cache_dir, &stats) == 0 && stats.f_frsize > 0 &&
      stats.f_bavail <= UINT64_MAX / stats.f_frsize)
    available = (uint64_t)stats.f_bavail * stats.f_frsize;
  gint64 now = g_get_monotonic_time();
  uint64_t elapsed = cache->last_trim ? (uint64_t)(now - cache->last_trim) / G_USEC_PER_SEC : UINT64_MAX;
  uint32_t policy = kosurf_cache_policy(cache->constrained, available, elapsed);
  gboolean constrained = (policy & CACHE_LOW_MEMORY) != 0;
  if (constrained != cache->constrained) {
    webkit_web_context_set_cache_model(cache->context, constrained ?
        WEBKIT_CACHE_MODEL_DOCUMENT_VIEWER : WEBKIT_CACHE_MODEL_DOCUMENT_BROWSER);
    cache->constrained = constrained;
  }
  if ((policy & CACHE_TRIM_DISK) && !cache->clearing) {
    cache->clearing = TRUE;
    cache->last_trim = now;
    g_object_ref(cache->context);
    webkit_website_data_manager_clear(cache->manager, WEBKIT_WEBSITE_DATA_DISK_CACHE,
                                     0, NULL, browser_cache_cleared, cache);
  }
  return G_SOURCE_CONTINUE;
}

static void browser_cache_start(WebKitWebContext *context, WebKitNetworkSession *session,
                                const char *home) {
  BrowserCache *cache = g_new0(BrowserCache, 1);
  cache->context = context;
  cache->manager = g_object_ref(webkit_network_session_get_website_data_manager(session));
  cache->cache_dir = g_build_filename(home, "cache", NULL);
  g_object_set_data_full(G_OBJECT(context), "kosurf-cache", cache, browser_cache_free);
  cache->source = g_timeout_add_seconds(30, browser_cache_check, cache);
  browser_cache_check(cache);
  g_print("cache: adaptive (%s)\n", cache->constrained ? "low memory" : "normal");
}

#endif
