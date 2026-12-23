# Native Home on KOSurf WebKit

Choose **Tools → KOSurf → Library** in KOReader, or tap the books icon in the toolbar. The address field opens the keyboard. Choose **Bookmarks → Offline demos** for the local samples. Home, Bookmarks and History share a native Rust view drawn into the browser page buffer with the existing FreeType text renderer. The local start document provides the navigation entry. Web pages have no JavaScript bridge to the lists.

- Use **⋯ → Add bookmark** on a web page. Tap again to remove it.
- In **Bookmarks**, tap **Pin** to show the site on Home. **Unpin** keeps the bookmark. Quick links show three per page with independent Previous and Next controls. Removing a bookmark also removes its pin.
- Open a row to revisit it. The × removes that row from the current list.
- Swipe vertically, use Next and Previous, or press the page buttons for longer lists.
- **Clear history** needs a second tap. Clearing the list preserves bookmarks, cookies, site storage and the current WebKit back stack.

The profile stores bookmarks and up to 200 distinct recent URLs in places.tsv. The v2 file adds pin state to the title, address and timestamp. KOSurf reads v1 records as unpinned. Back up the old profile before downgrading because v1 cannot read the new format. The store excludes local files, embedded credentials and common sign-in and token URLs. Ordinary URLs can contain sensitive path and query data. Treat the profile image as private. The file is saved by atomic replacement and survives switching WebKit modes.

## Startup and persistence

Home paints before WebKit starts. The next idle callback warms the local start document so the first link usually opens with a running engine. This does not fetch any pinned sites. A link tapped during cookie cleanup waits for cleanup to finish. Direct launches and resumed pages start WebKit immediately.

The keyboard reuses its layout until the geometry or mode changes. Ordinary typing redraws the address field. Shift, symbol changes, validation messages and rotation can trigger larger redraws. The panel library schedules updates for frames and ghosting cleanup. Older libraries without `kosurf_eink_next_ms` retain the 100 ms timer.

The history worker batches visits for 150 ms and finishes pending saves on normal exit. Abrupt power loss can discard recent visits. Bookmarks, pins, deletions and clearing history still wait for storage.

## Cache behavior

WebKit handles HTTP caching and validation. The Rust policy reads available RAM every 30 seconds, switches to the low-memory cache model at 96 MiB or below, and restores the regular model at 160 MiB or above. Below 48 MiB of free space in the profile, it requests an asynchronous HTTP disk-cache clear at most once per hour per process. Cookies and website storage are excluded. This does not make arbitrary pages available offline.

WebKit keeps the most recent pages in memory, so Back shows them as they were without loading them again. Pages that WebKit cannot suspend still reload. The low-memory cache model keeps none, and artifact sessions turn this off. A page restored this way asks for the current Article Mode setting, because it may have changed in the meantime.

At startup the page process gets a memory limit of 512 MiB when at least 600 MiB is available, and 384 MiB otherwise. WebKit starts dropping its caches at 65% of the limit and drops as much as it can at 85%.

## Ads and trackers

`wpe/blocked-hosts.txt` lists advertising and tracking hosts. `wpe/blocks.rs` turns it into WebKit content rules that stop other sites from loading anything from those hosts or their subdomains. Opening one of the sites directly still works. WebKit compiles the rules once and stores them in `cache/content-filters` in the profile; a changed list gets a new name and is compiled again. The menu row **Block ads and trackers** turns this off for all sites, saves the choice and reloads the page. Artifact sessions use their own stricter rules instead.

## Build and verification

Use Rust 2021 with the GNU armhf target for the in-engine library. The power helper and optional external supervisor use the musl target.

```sh
rustup target add armv7-unknown-linux-gnueabihf armv7-unknown-linux-musleabihf
rustc --edition=2021 --test wpe/browser.rs -o /tmp/kosurf-browser-test
/tmp/kosurf-browser-test
tools/build-wpe-browser.sh /tmp/kosurf-archives
tools/build-wpe-power.sh /tmp/kosurf-wpe-power
```

The Debian packager builds all three Rust archives automatically or accepts a prebuilt directory via KOSURF_RUST_ARCHIVES. Use `tools/package-kobo-wpe.sh WPE_OUT FBINK_BUILD STAGE` with the pinned FBInk checkout from `eink/build.sh` built with `make staticlib KOBO=true MINIMAL=true PIC=true CC=arm-linux-gnueabihf-gcc AR=arm-linux-gnueabihf-ar RANLIB=arm-linux-gnueabihf-ranlib STRIP=arm-linux-gnueabihf-strip`. The linker consumes FBInk and libi2c archives. WebKit uses its own Rust refresh implementation in `wpe/ink.rs`. The C policy under `eink/src` remains for Chromium only.

The ARM-specific WebKit, Linux and FBInk bindings in host.rs, guard.rs and ink.rs were migrated using C2Rust and adapted for stable Rust. They include unsafe native ABI calls. Keep the pinned headers in sync when upgrading libraries. No transpiler runs at build time. Use KOSURF_POWER_BIN for a prebuilt static power helper. Install engine.img and kosurf-wpe-power together with the browser closed. The sleep notification uses SIGWINCH to leave SIGUSR1 available to JavaScriptCore. Keep the profile in data/ intact during upgrades and rollbacks.
