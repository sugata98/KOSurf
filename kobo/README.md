# KOSurf on a Kobo

## Where things go

| On the Kobo | What it is |
| --- | --- |
| `.adds/kosurf/` | KOSurf itself: `kosurf`, `kosurf.sh`, `ui/`, Chromium's `.pak` and `.dat` files, `libkosurf-eink.so`, `lib/`, `fonts/` |
| `.adds/kosurf/data/` | What KOSurf writes: `positions.json`, `profile/` (cookies, cache), `kosurf.log`, `handoff` |
| `.adds/koreader/plugins/kosurf.koplugin/` | The KOReader plugin |
| `kosurf/` | Pages you save to read in kosurf: the library |

## Starting KOSurf

From KOReader: **Tools › KOSurf** offers Library, Continue on (the last
site you read), and Open an address. Web addresses turn Wi-Fi on first, as
KOReader does for its own network features; the library opens without it.

KOReader keeps the touchscreen and buttons to itself (it grabs the input
devices), so the plugin closes them, runs `kosurf.sh` and waits, then
opens them again and redraws. KOReader's own internal event source is left
alone.

`kosurf.sh [address]` can also be run by hand over SSH, with nothing else
using the screen. See the top of the script for the settings it reads.

## When KOSurf closes

KOSurf leaves a note in `data/handoff`:

```
reason=sleep        the power button was pressed
reason=exit         Close kosurf was chosen from the menu
url=https://...     the page you were on (only web pages and saved files)
```

On `sleep` the plugin puts the Kobo to sleep as KOReader normally would,
and reopens KOSurf on the same page when it wakes; the reading position
brings you back to where you were. On `exit` it remembers the page for
**Continue on**. With no note and a non-zero exit, KOSurf stopped
unexpectedly and the plugin says where the log is.

## Tests

```
sh kobo/test-kosurf-sh.sh
cd koreader/kosurf.koplugin && luajit spec/kosurf_launcher_spec.lua
```

## Private test package

The test layout uses the fixed path `/mnt/onboard/.adds/kosurf`. Its ELF
interpreter points at the Debian ARM loader in that folder so Chromium child
processes also use the packaged runtime. Keep the folder name unchanged.
No system libraries or other KOReader plugins are replaced.

Use a Debian 12 build environment with an armhf APT index, binutils,
patchelf and dpkg. In a new directory, download the runtime packages listed
in `runtime-packages.txt`. For current security updates, use the package
names before the first underscore and request the armhf architecture
(except for the architecture-independent font package).

```sh
bash tools/package-kobo.sh /path/to/out/kosurf /path/to/libkosurf-eink.so /path/to/debs /path/to/new-stage
```

For a fresh installation, copy the contents of the staging folder,
including `.adds`, to the Kobo's USB volume. Place trusted HTML files in
`kosurf/`. Safely eject, unplug and restart KOReader. Choose Tools → KOSurf
→ Library. To return, tap More → Close KOSurf. In full screen, tap the top
edge to bring back the toolbar. The browser runs without a sandbox. Keep
test sessions offline and avoid account logins.

If launch fails, keep `.adds/kosurf/data/kosurf.log` and the previous
`kosurf.old.log`. To uninstall, exit KOSurf, then remove only
`.adds/koreader/plugins/kosurf.koplugin` and `.adds/kosurf` after backing
up any reading progress under `.adds/kosurf/data`. The top-level
`kosurf/` folder contains your articles and can be kept.

## Reducing ghosting on Libra Colour

The launcher uses GL16 for motion and GC16 for isolated changes. A single
redraw of at least 45% of the panel requests a full flash after 650 ms
without another large redraw. Touch release restarts that timer. Smaller
animations can continue without blocking the page cleanup. Automatic flashes
are at least 1.8 seconds apart. After five quality or clean updates, a
1.4 second pause also triggers a full flash. The 100 ms timer can add up
to one tick of latency. More → Clear ghosting still flashes immediately.

Set `KOSURF_EINK_FLASH_AREA` to a larger percentage in kosurf.sh for fewer
page flashes. Set it to 0 to revert to count-based refreshes. Set
`KOSURF_EINK_FULL_EVERY` to 0 to disable count-based flashes. Neither option
disables manual cleanup. The waveform choices are runtime preferences and
can be changed without rebuilding Chromium.
