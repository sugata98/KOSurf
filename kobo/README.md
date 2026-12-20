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

## Hardened launcher (stock firmware)

KOSurf runs without root on the stock firmware, tested on a Libra Colour
running firmware 4.46.23852. Build the static ARM helper (kobo/guard.c) with
the Debian arm-linux-gnueabihf compiler and libc6-dev-armhf-cross;
tools/package-kobo.sh does this. Run `sh tools/test-guard.sh` as root in a
disposable ARM Linux container to exercise the filter, the device hand-over
and, in a privileged container, the saved profile. Run
`sh kobo/test-kosurf-sh.sh` to test argument handling.

The launcher uses a private directory under /tmp for the session. The
supervisor (kosurf-guard, still root) temporarily gives GID 64723 access to
fb0 and input events 0–3, and restores the original groups and modes after
the browser exits. Unexpected ownership or modes stop the launch. A hard kill
of the supervisor can interrupt cleanup; restart the reader if the log lacks
restoration records. No firmware or boot scripts are changed.

The browser runs as UID/GID 64723 with one supplementary group, 3003: Kobo
kernels come from Android and allow internet sockets only to that group. It
has no new privileges and a process-wide seccomp deny list. The kernel has
no namespaces, so Chromium's own sandbox stays off: every page shares the
browser's identity, its profile and its access to input and readable
storage. A hostile page cannot gain root, but can reach other sites' data
inside KOSurf.

The saved profile (cookies, sign-ins, site data) is an ext4 image,
data/profile.img, because the Kobo's storage is FAT and cannot keep files
private to one user. On first launch the launcher unpacks the empty image
the package ships (profile-empty.img.gz, 256 MB once unpacked), then mounts
it for each session (nosuid, nodev, noexec) owned by the browser's user,
and unmounts it on exit. If it cannot be mounted, the session gets a
throwaway profile and the first lines of data/kosurf.log say why. Anyone
with the Kobo on USB can copy the image, as with any browser profile on a
computer. Delete data/profile.img to sign out of everything.

The plugin refreshes the article index before launch, since the browser
cannot write it. Positions, orientation, the Article mode preference and the
handoff note return to storage on a clean exit.

## Working over Wi-Fi (developers)

KOReader's own SSH server (Tools → More tools → SSH server) gives a shell on
the Kobo over Wi-Fi, so a change can be installed and checked without USB.

1. Put your public key in `.adds/koreader/settings/SSH/authorized_keys`.
2. In KOReader, turn the SSH server on; it shows the Kobo's address and port
   2222. Keep "Login without password" off.
3. Create an empty file `.adds/kosurf/devtools`. KOSurf then starts
   Chromium's remote debugging on the Kobo itself (127.0.0.1:9222 only).
4. `ssh -p 2222 -L 9222:127.0.0.1:9222 root@<address>`, then drive KOSurf
   with `node tools/kobo-devtools.mjs` (pages, eval, open, shot, tap, watch).

The SSH server runs as root: turn it off and delete the `devtools` file when
you are done.

## Verify database locking on ARM

Run `tools/apply-chromium.sh` before building. The script applies
`chromium/patches/arm-file-lock.patch` once and stops on incompatible source.
On the Libra Colour the previous binary sent invalid negative offsets to
the kernel for whole-file LevelDB locks. Chromium then repeatedly tried
to repair web storage. The ARM Linux patch passes an initialized flock64
to the matching kernel interface for both locking and unlocking.

For a running browser with a saved profile and a single session directory,
run this check from the repository through your existing Kobo SSH connection.

```sh
ssh kobo 'sh -s -- /tmp/kosurf.*/browser/profile /mnt/onboard/.adds/kosurf/data/kosurf.log' < tools/check-profile-locks.sh
```

Exit 0 indicates no logged lock errors and an initialized LevelDB. Exit 1
means lock errors were recorded. Exit 2 means the check was inconclusive.
This checks local storage only. Website verification is a separate test.
