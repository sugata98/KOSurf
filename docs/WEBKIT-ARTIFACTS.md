# Claude artifacts on KOSurf WebKit

Open an artifact the usual way, from Claude's library or a chat, or open its address on claude.ai under `/artifact/`. KOSurf saves the artifact address in its private runtime folder and its WebKit process exits with status 42. The launcher restarts WebKit in compatibility mode with the same profile, and it opens the artifact. Leaving the artifact (Back, or any other address) switches back the same way; Back returns to the last Claude library or chat page. The launcher stops after more than four switches within ten seconds of each other.

If Claude reports “Couldn’t load artifact”, KOSurf presses Claude's own **Try again** button for you, at most twice; reloading the page does not clear that error. Some artifacts cannot open on this Kobo at all: Claude Sheets need WebAssembly, which WebKit does not offer on 32-bit ARM.

Compatibility mode is chosen when the browser starts. It uses your existing WebKit profile. The view applies a WebKit content filter before enabling third-party cookies for the session. The filter limits top-level pages to Claude artifact addresses and allows HTTPS requests to claude.ai, claudeusercontent.com and subdomains of claudeusercontent.com. Service and shared workers are disabled in this view. Links, fonts and other resources hosted elsewhere may fail to load. Close the viewer and open the regular Library for general browsing. Normal launches retain the default cookie policy.

If the filter cannot be installed, the browser keeps its default policy. The log reports whether compatibility was enabled. Stock Kobo firmware lacks WebKit’s usual per-process sandbox. This mode does not provide a replacement for it.

## Regression checks

- Use a local HTTPS fixture with separate test hosts for the parent, allowed frame and unrelated frame. Substitute the test hosts in a test-only build. Each frame sets a Secure, HttpOnly, SameSite=None test cookie, then requests another path on its own host.
- Confirm the default policy does not send either third-party cookie. In compatibility mode, confirm the allowed frame sends the test cookie and the unrelated frame makes no request.
- With the fixture's library page leading to an artifact that fails once, confirm the browser exits with status 42, resumes into the artifact, presses Try again once and loads it on the second visit.
- Verify keyboard entry and the Continue button with the offscreen self-test. On the Kobo, open an artifact from Claude's library, confirm the title and changing diagram appear without another sign-in, and that Back returns to the library.

## Building the optional Rust supervisor

The supervisor runs outside the engine image. It waits for the guard, checks for remaining processes rooted in the engine and waits up to one second after TERM before escalating to KILL. The next guard only starts after the scan is clear. The launcher still manages the mounts, power helper and KOReader handoff.

On a Rust host, run these commands from the checkout.

```sh
rustup target add armv7-unknown-linux-musleabihf
tools/build-wpe-supervisor.sh /tmp/kosurf-supervisor
rustc --edition=2021 --test wpe/supervisor.rs -o /tmp/test-supervisor
/tmp/test-supervisor
```

The Debian packager builds it when the Rust target is available. To supply a cross-build, set `KOSURF_SUPERVISOR_BIN` to its path inside the packaging environment. For an existing installation, close KOSurf and copy both the executable and `wpe/kosurf.sh` to `.adds/kosurf-webkit/`. Leave `data/` intact.

To use the shell loop, set `KOSURF_SUPERVISOR=shell` before launch or move the helper out of the folder with KOSurf closed. A missing helper also selects the shell loop. A failed process scan stops startup or switching. Check `data/kosurf.log` for `supervisor:` lines. The switch-cleanup duration excludes the old browser's shutdown and the next WebKit startup.
