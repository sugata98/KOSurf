# Claude artifacts on KOSurf WebKit

Open a direct HTTPS artifact address on claude.ai under `/artifact/` using KOReader’s **Tools → KOSurf → Open an address**. If you reached an artifact through the Claude library and see the browser or cookie error, close KOSurf while the artifact is displayed. Choose **Continue on claude.ai** to restart directly into that artifact. If Claude reports “Couldn’t load artifact”, try its **Try again** button once.

Compatibility mode activates only at launch. It uses your existing WebKit profile. The view applies a WebKit content filter before enabling third-party cookies for the session. The filter limits top-level pages to Claude artifact addresses and allows HTTPS requests to claude.ai, claudeusercontent.com and subdomains of claudeusercontent.com. Service and shared workers are disabled in this view. Links, fonts and other resources hosted elsewhere may fail to load. Close the viewer and open the regular Library for general browsing. Normal launches retain the default cookie policy.

If the filter cannot be installed, the browser keeps its default policy. The log reports whether compatibility was enabled. Stock Kobo firmware lacks WebKit’s usual per-process sandbox. This mode does not provide a replacement for it.

## Regression checks

- Use a local HTTPS fixture with separate test hosts for the parent, allowed frame and unrelated frame. Substitute the test hosts in a test-only build. Each frame sets a Secure, HttpOnly, SameSite=None test cookie, then requests another path on its own host.
- Confirm the default policy does not send either third-party cookie. In compatibility mode, confirm the allowed frame sends the test cookie and the unrelated frame makes no request.
- Verify keyboard entry and the Continue button with the offscreen self-test. On the Kobo, reopen the same artifact with Continue and confirm the title and changing diagram appear without another sign-in.
