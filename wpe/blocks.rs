// SPDX-License-Identifier: GPL-3.0-or-later
//! WebKit content rules for the hosts in blocked-hosts.txt.
use std::{
    ffi::{c_char, CString},
    sync::OnceLock,
};

const HOSTS: &str = include_str!("blocked-hosts.txt");

fn hosts() -> impl Iterator<Item = &'static str> {
    HOSTS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// One rule per host, for requests that another site makes.
fn rules() -> String {
    let rules: Vec<String> = hosts()
        .map(|h| {
            format!(
                r#"{{"trigger":{{"url-filter":"^https?://([^/:]+\\.)?{}[/:]","load-type":["third-party"]}},"action":{{"type":"block"}}}}"#,
                h.replace('.', r"\\.")
            )
        })
        .collect();
    format!("[{}]", rules.join(","))
}

/// Names the compiled rules, so a changed list is compiled again.
fn id(rules: &str) -> String {
    let hash = rules.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    format!("blocked-hosts-{hash:016x}")
}

fn prepared() -> &'static (CString, CString) {
    static RULES: OnceLock<(CString, CString)> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules = rules();
        let id = CString::new(id(&rules)).unwrap_or_default();
        (CString::new(rules).unwrap_or_default(), id)
    })
}
#[no_mangle]
pub extern "C" fn kosurf_block_rules() -> *const c_char {
    prepared().0.as_ptr()
}
#[no_mangle]
pub extern "C" fn kosurf_block_rules_id() -> *const c_char {
    prepared().1.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hosts_are_plain_sorted_and_listed_once() {
        let all: Vec<_> = hosts().collect();
        assert!(all.len() > 100);
        assert!(all.windows(2).all(|w| w[0] < w[1]));
        for h in all {
            assert!(h.contains('.') && !h.starts_with('.') && !h.ends_with('.'));
            assert!(h
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b)));
        }
    }
    #[test]
    fn sign_in_and_bot_checks_are_never_blocked() {
        for needed in [
            "accounts.google.com",
            "appleid.apple.com",
            "challenges.cloudflare.com",
            "claude.ai",
            "claudeusercontent.com",
            "hcaptcha.com",
            "js.stripe.com",
            "login.microsoftonline.com",
            "www.google.com",
            "www.gstatic.com",
            "www.recaptcha.net",
        ] {
            assert!(!hosts().any(|h| needed == h || needed.ends_with(&format!(".{h}"))));
        }
    }
    #[test]
    fn rules_cover_subdomains_of_other_sites_only() {
        let r = rules();
        assert_eq!(
            r.matches(r#""load-type":["third-party"]"#).count(),
            hosts().count()
        );
        assert!(r.contains(r#""^https?://([^/:]+\\.)?doubleclick\\.net[/:]""#));
        assert_ne!(id(&r), id("[]"));
    }
}
