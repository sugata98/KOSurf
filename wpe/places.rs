//! Profile-local bookmarks and recent visits.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HISTORY_LIMIT: usize = 200;
const URL_LIMIT: usize = 8192;
const TITLE_LIMIT: usize = 512;
const FILE_NAME: &str = "places.tsv";
const LEGACY_HEADER: &str = "kosurf-places-v1";
const HEADER: &str = "kosurf-places-v2";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub url: String,
    pub title: String,
    pub time: u64,
    pub pinned: bool,
}

pub struct Places {
    pub bookmarks: Vec<Entry>,
    pub history: Vec<Entry>,
    dir: PathBuf,
    writable: bool,
    writer: Option<HistoryWriter>,
}

struct Snapshot {
    bookmarks: Vec<Entry>,
    history: Vec<Entry>,
}

#[derive(Default)]
struct WriteState {
    pending: Option<Snapshot>,
    writing: bool,
    draining: bool,
    stop: bool,
    failed: bool,
}

struct HistoryWriter {
    shared: Arc<(Mutex<WriteState>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl HistoryWriter {
    fn start(dir: PathBuf) -> io::Result<Self> {
        let shared = Arc::new((Mutex::new(WriteState::default()), Condvar::new()));
        let runner = Arc::clone(&shared);
        let thread = thread::Builder::new()
            .name("kosurf-history".into())
            .spawn(move || Self::run(&dir, &runner))?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    fn run(dir: &Path, (lock, ready): &(Mutex<WriteState>, Condvar)) {
        let mut state = lock.lock().unwrap();
        loop {
            state = ready
                .wait_while(state, |state| state.pending.is_none() && !state.stop)
                .unwrap();
            if state.stop {
                break;
            }
            // Briefly batch redirects and title updates. The pending slot keeps
            // just one snapshot, even when I/O is slower than incoming visits.
            state = ready
                .wait_timeout_while(state, Duration::from_millis(150), |state| !state.draining)
                .unwrap()
                .0;
            let snapshot = state.pending.take().unwrap();
            state.writing = true;
            drop(state);

            let result = write_entries(dir, &snapshot.bookmarks, &snapshot.history);

            state = lock.lock().unwrap();
            state.failed = result.is_err();
            state.writing = false;
            ready.notify_all();
        }
    }

    fn queue(&self, snapshot: Snapshot) {
        let (lock, ready) = &*self.shared;
        lock.lock().unwrap().pending = Some(snapshot);
        ready.notify_one();
    }

    fn drain(&self) -> bool {
        let (lock, ready) = &*self.shared;
        let mut state = lock.lock().unwrap();
        state.draining = true;
        ready.notify_all();
        state = ready
            .wait_while(state, |state| state.writing || state.pending.is_some())
            .unwrap();
        state.draining = false;
        !state.failed
    }

    fn mark_saved(&self) {
        self.shared.0.lock().unwrap().failed = false;
    }
}

impl Drop for HistoryWriter {
    fn drop(&mut self) {
        let (lock, ready) = &*self.shared;
        lock.lock().unwrap().stop = true;
        ready.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Places {
    fn drop(&mut self) {
        if self.writer.is_some() && !self.flush() {
            eprintln!("places: the last visits could not be saved");
        }
    }
}

impl Places {
    pub fn open(dir: &Path) -> Self {
        let (bookmarks, history, writable) = match File::open(dir.join(FILE_NAME)) {
            Ok(file) => match read_entries(BufReader::new(file)) {
                Ok((bookmarks, history)) => (bookmarks, history, true),
                Err(_) => (Vec::new(), Vec::new(), false),
            },
            Err(error) => (
                Vec::new(),
                Vec::new(),
                error.kind() == io::ErrorKind::NotFound,
            ),
        };
        Self {
            bookmarks,
            history,
            dir: dir.to_owned(),
            writable,
            writer: None,
        }
    }

    /// For a profile that is thrown away on closing: refuse changes instead of
    /// accepting ones that would be lost.
    pub fn make_read_only(&mut self) {
        self.writable = false;
    }

    pub fn visit(&mut self, url: &str, title: &str) -> bool {
        let Some(mut entry) = new_entry(url, title) else {
            return false;
        };
        let mut history = self.history.clone();
        if let Some(index) = history.iter().position(|entry| entry.url == url) {
            let previous = history.remove(index);
            if entry.title.is_empty() {
                entry.title = previous.title;
            }
        }
        history.insert(0, entry);
        history.truncate(HISTORY_LIMIT);
        if !self.writable {
            return false;
        }
        if self.writer.is_none() {
            self.writer = HistoryWriter::start(self.dir.clone()).ok();
        }
        if let Some(writer) = &self.writer {
            writer.queue(Snapshot {
                bookmarks: self.bookmarks.clone(),
                history: history.clone(),
            });
            self.history = history;
            true
        } else {
            // Fall back to synchronous persistence if a worker cannot start.
            self.replace(self.bookmarks.clone(), history)
        }
    }

    /// Wait for the latest accepted visit, retrying failed writes.
    pub fn flush(&mut self) -> bool {
        if !self.writable {
            return false;
        }
        let Some(writer) = &self.writer else {
            return true;
        };
        if !writer.drain() {
            if write_entries(&self.dir, &self.bookmarks, &self.history).is_err() {
                return false;
            }
            writer.mark_saved();
        }
        true
    }

    pub fn toggle(&mut self, url: &str, title: &str) -> bool {
        let mut bookmarks = self.bookmarks.clone();
        if let Some(index) = bookmarks.iter().position(|entry| entry.url == url) {
            bookmarks.remove(index);
        } else {
            let Some(entry) = new_entry(url, title) else {
                return false;
            };
            bookmarks.insert(0, entry);
        }
        self.replace(bookmarks, self.history.clone())
    }

    pub fn saved(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|entry| entry.url == url)
    }

    pub fn toggle_pin(&mut self, index: usize) -> bool {
        let mut bookmarks = self.bookmarks.clone();
        let Some(entry) = bookmarks.get_mut(index) else {
            return false;
        };
        entry.pinned = !entry.pinned;
        self.replace(bookmarks, self.history.clone())
    }

    pub fn remove(&mut self, history: bool, index: usize) -> bool {
        let mut bookmarks = self.bookmarks.clone();
        let mut visits = self.history.clone();
        let entries = if history { &mut visits } else { &mut bookmarks };
        if index >= entries.len() {
            return false;
        }
        entries.remove(index);
        self.replace(bookmarks, visits)
    }

    pub fn clear_history(&mut self) -> bool {
        self.replace(self.bookmarks.clone(), Vec::new())
    }

    fn replace(&mut self, bookmarks: Vec<Entry>, history: Vec<Entry>) -> bool {
        if !self.writable {
            return false;
        }
        if let Some(writer) = &self.writer {
            // The synchronous snapshot supersedes every earlier history write,
            // including one that failed.
            writer.drain();
        }
        if write_entries(&self.dir, &bookmarks, &history).is_err() {
            return false;
        }
        if let Some(writer) = &self.writer {
            writer.mark_saved();
        }
        self.bookmarks = bookmarks;
        self.history = history;
        true
    }
}

fn clean_title(title: &str) -> String {
    title
        .chars()
        .filter(|c| !c.is_control())
        .take(TITLE_LIMIT)
        .collect()
}

fn new_entry(url: &str, title: &str) -> Option<Entry> {
    allowed_url(url).then(|| Entry {
        url: url.to_owned(),
        title: clean_title(title),
        pinned: false,
        time: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    })
}

pub(super) fn allowed_url(url: &str) -> bool {
    if url.len() > URL_LIMIT
        || url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return false;
    }
    let Some((scheme, address)) = url.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return false;
    }
    let split = address.find(['/', '?', '#']).unwrap_or(address.len());
    let (authority, tail) = address.split_at(split);
    if authority.is_empty() || authority.contains(['@', '%']) {
        return false;
    }

    let path = tail.split(['?', '#']).next().unwrap_or_default();
    if path.split('/').any(|part| {
        let name = decoded_name(part);
        matches!(
            name.as_str(),
            "auth"
                | "authorize"
                | "oauth"
                | "oauth2"
                | "sso"
                | "token"
                | "login"
                | "signin"
                | "password-reset"
                | "reset-password"
        )
    }) {
        return false;
    }
    !tail[path.len()..].split(['?', '#', '&', ';']).any(|part| {
        let (key, _) = part.split_once('=').unwrap_or((part, ""));
        let name = decoded_name(key).replace(['-', '_', '.'], "");
        name.contains("token")
            || name.contains("password")
            || name.ends_with("secret")
            || name.starts_with("xamz")
            || name.starts_with("xgoog")
            || matches!(
                name.as_str(),
                "auth"
                    | "authorization"
                    | "code"
                    | "credential"
                    | "credentials"
                    | "apikey"
                    | "signature"
                    | "sig"
                    | "session"
                    | "sessionid"
                    | "samlresponse"
                    | "samlrequest"
                    | "assertion"
                    | "xamzcredential"
            )
    })
}

fn decoded_name(input: &str) -> String {
    let mut output = Vec::with_capacity(input.len());
    let mut bytes = input.as_bytes().iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let mut digits = bytes.clone();
            if let (Some(high), Some(low)) = (digits.next(), digits.next()) {
                if let (Some(high), Some(low)) =
                    ((high as char).to_digit(16), (low as char).to_digit(16))
                {
                    output.push((high * 16 + low) as u8);
                    bytes = digits;
                    continue;
                }
            }
        }
        output.push(byte);
    }
    String::from_utf8_lossy(&output).to_ascii_lowercase()
}

fn read_entries(reader: impl BufRead) -> io::Result<(Vec<Entry>, Vec<Entry>)> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid places file");
    let mut lines = reader.lines();
    let legacy = match lines.next().transpose()?.as_deref() {
        Some(LEGACY_HEADER) => true,
        Some(HEADER) => false,
        _ => return Err(invalid()),
    };
    let mut bookmarks = Vec::new();
    let mut history = Vec::new();
    for line in lines {
        let line = line?;
        let mut fields = line.splitn(4, '\t');
        let (list, pinned) = match fields.next() {
            Some("b") => (&mut bookmarks, false),
            Some("p") if !legacy => (&mut bookmarks, true),
            Some("h") => (&mut history, false),
            _ => return Err(invalid()),
        };
        let time = fields
            .next()
            .and_then(|value| value.parse().ok())
            .ok_or_else(invalid)?;
        let url = fields.next().ok_or_else(invalid)?;
        let title = fields.next().ok_or_else(invalid)?;
        if allowed_url(url) && !list.iter().any(|entry: &Entry| entry.url == url) {
            list.push(Entry {
                url: url.to_owned(),
                title: clean_title(title),
                time,
                pinned,
            });
        }
    }
    history.truncate(HISTORY_LIMIT);
    Ok((bookmarks, history))
}

fn write_entries(dir: &Path, bookmarks: &[Entry], history: &[Entry]) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(dir)?;
    let (temporary, file) = loop {
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let name = dir.join(format!(".places-{}-{serial}.tmp", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&name)
        {
            Ok(file) => break (name, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| {
        let mut output = BufWriter::new(file);
        writeln!(output, "{HEADER}")?;
        for (kind, entries) in [("b", bookmarks), ("h", history)] {
            for entry in entries {
                let kind = if entry.pinned && kind == "b" {
                    "p"
                } else {
                    kind
                };
                writeln!(
                    output,
                    "{kind}\t{}\t{}\t{}",
                    entry.time, entry.url, entry.title
                )?;
            }
        }
        output.flush()?;
        output.get_ref().sync_all()?;
        fs::rename(&temporary, dir.join(FILE_NAME))
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Profile(PathBuf);

    impl Profile {
        fn new() -> Self {
            static SERIAL: AtomicU64 = AtomicU64::new(0);
            let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
            Self(std::env::temp_dir().join(format!(
                "kosurf-places-test-{}-{serial}",
                std::process::id()
            )))
        }
    }

    impl Drop for Profile {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_temporary_profile_refuses_changes() {
        let profile = Profile::new();
        let url = "https://example.com/";
        let mut places = Places::open(&profile.0);
        places.make_read_only();
        assert!(!places.toggle(url, "Example"));
        assert!(!places.visit(url, "Example"));
        assert!(!places.clear_history());
        assert!(places.bookmarks.is_empty() && places.history.is_empty());
        assert!(!profile.0.join(FILE_NAME).exists());
    }

    #[test]
    fn migrates_legacy_bookmarks_and_keeps_pins_independent_of_history() {
        let profile = Profile::new();
        let url = "https://example.com/";
        fs::create_dir_all(&profile.0).unwrap();
        let file = profile.0.join(FILE_NAME);
        fs::write(
            &file,
            format!("{LEGACY_HEADER}\nb\t12\t{url}\tExample\nh\t13\t{url}\tExample\n"),
        )
        .unwrap();
        let mut places = Places::open(&profile.0);
        assert!(places.saved(url));
        assert!(!places.bookmarks[0].pinned);
        assert!(places.toggle_pin(0));
        assert!(places.clear_history());
        let mut places = Places::open(&profile.0);
        assert_eq!(places.bookmarks[0].time, 12);
        assert!(places.bookmarks[0].pinned);
        assert!(places.history.is_empty());
        assert!(places.toggle_pin(0));
        assert!(!Places::open(&profile.0).bookmarks[0].pinned);
        assert!(places.toggle_pin(0));
        assert!(places.remove(false, 0));
        assert!(places.toggle(url, "Example"));
        assert!(!Places::open(&profile.0).bookmarks[0].pinned);
    }

    #[test]
    fn keeps_bookmarks_and_deduplicates_recent_visits_across_restarts() {
        let profile = Profile::new();
        let mut places = Places::open(&profile.0);
        let saved = "https://example.com/?query=tea&page=1";
        assert!(places.toggle(saved, "Café\tTea\n"));
        assert!(places.visit(saved, "Café"));
        assert!(places.visit("https://example.org/", "Other"));
        assert!(places.visit(saved, ""));
        assert!(places.flush());
        let mut places = Places::open(&profile.0);
        assert!(places.saved(saved));
        assert_eq!(places.bookmarks[0].title, "CaféTea");
        assert_eq!(places.history.len(), 2);
        assert_eq!(places.history[0].title, "Café");
        assert!(places.remove(true, 1));
        assert!(!places.remove(true, 1));
        assert!(places.clear_history());
        let mut places = Places::open(&profile.0);
        assert!(places.history.is_empty());
        assert!(places.toggle(saved, ""));
        assert!(!Places::open(&profile.0).saved(saved));
    }

    #[test]
    fn limits_history_without_evicting_bookmarks() {
        let profile = Profile::new();
        let mut places = Places::open(&profile.0);
        places.history = (0..HISTORY_LIMIT)
            .map(|index| new_entry(&format!("https://example.com/{index}"), "").unwrap())
            .collect();
        places.bookmarks = places.history.clone();
        let url = "https://example.com/new";
        assert!(places.toggle(url, ""));
        assert!(places.visit(url, ""));
        assert!(places.flush());
        let places = Places::open(&profile.0);
        assert_eq!(places.history.len(), HISTORY_LIMIT);
        assert_eq!(places.history[0].url, url);
        assert_eq!(places.bookmarks.len(), HISTORY_LIMIT + 1);
    }

    #[test]
    fn rejects_credentials_and_authentication_urls() {
        for url in [
            "file:///tmp/secret",
            "javascript:alert(1)",
            "https://user:password@example.com/",
            "https://user%40example.com/",
            "https://example.com/oauth/callback",
            "https://example.com/?access%5Ftoken=x",
            "https://example.com/#id_token=x",
            "https://example.com/?X-Amz-Signature=x",
        ] {
            assert!(!allowed_url(url), "{url}");
        }
        assert!(allowed_url(
            "https://example.com/?q=some%20words&sort=new#results"
        ));
    }

    #[test]
    fn drop_drains_coalesced_visits_and_preserves_ordered_bookmark_updates() {
        let profile = Profile::new();
        let mut places = Places::open(&profile.0);
        assert!(places.toggle("https://example.org/", "Bookmark"));
        for i in 0..HISTORY_LIMIT {
            assert!(places.visit(&format!("https://example.com/{i}"), "Before clear"));
        }
        assert!(places.toggle_pin(0));
        assert!(places.remove(true, 0));
        assert_eq!(Places::open(&profile.0).history.len(), HISTORY_LIMIT - 1);
        assert!(places.clear_history());
        assert!(places.visit("https://example.com/after", "After clear"));
        drop(places);

        let places = Places::open(&profile.0);
        assert!(places.bookmarks[0].pinned);
        assert_eq!(places.history.len(), 1);
        assert_eq!(places.history[0].url, "https://example.com/after");
    }

    #[test]
    fn flush_reports_failure_and_retries_latest_snapshot() {
        let profile = Profile::new();
        let mut places = Places::open(&profile.0);
        let file = profile.0.join(FILE_NAME);
        fs::create_dir_all(&file).unwrap();
        assert!(places.visit("https://example.com/", "Queued"));
        assert!(!places.flush());
        fs::remove_dir(&file).unwrap();
        assert!(places.flush());
        assert_eq!(Places::open(&profile.0).history[0].title, "Queued");
    }

    #[test]
    #[ignore = "local filesystem timing harness"]
    fn measures_async_visits_against_per_visit_sync() {
        use std::time::Instant;

        let run = |sync| {
            let profile = Profile::new();
            let mut places = Places::open(&profile.0);
            let start = Instant::now();
            for i in 0..HISTORY_LIMIT {
                assert!(places.visit(&format!("https://example.com/{i}"), "Example"));
                if sync {
                    assert!(places.flush());
                }
            }
            let submit = start.elapsed();
            assert!(places.flush());
            (submit, start.elapsed())
        };
        let (submit, finish) = run(false);
        let (sync, _) = run(true);
        eprintln!("200 visits: async submission {submit:?}, with final flush {finish:?}; flush each visit {sync:?}");
    }

    #[test]
    fn write_failure_does_not_change_memory() {
        let profile = Profile::new();
        let mut places = Places::open(&profile.0);
        assert!(places.visit("https://example.com/", ""));
        assert!(places.flush());
        fs::remove_file(profile.0.join(FILE_NAME)).unwrap();
        fs::create_dir(profile.0.join(FILE_NAME)).unwrap();
        assert!(!places.clear_history());
        assert_eq!(places.history.len(), 1);
        assert_eq!(fs::read_dir(&profile.0).unwrap().count(), 1);
    }
}
