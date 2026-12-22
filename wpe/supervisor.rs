// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Host-side supervisor for the mounted WPE engine. The Rust guard retains
// responsibility for the chroot, browser identity and seccomp filter.

use std::collections::HashSet;
use std::env;
use std::ffi::{c_int, c_long, c_ulong, c_void, OsStr};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, ExitStatus};
use std::sync::atomic::{AtomicI32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const ENGINE_ROOT: &str = "/tmp/kosurf-webkit";
const REFUSED: i32 = 125;
const SWITCH_FAILED: i32 = 3;
const SWITCH_REQUESTED: i32 = 42;
const SWITCH_INTERVAL: Duration = Duration::from_secs(10);
const MAX_RAPID_SWITCHES: u32 = 4;
const POLL_INTERVAL: Duration = Duration::from_millis(20);
const GRACE_PERIOD: Duration = Duration::from_secs(1);

const SIGHUP: c_int = 1;
const SIGINT: c_int = 2;
const SIGKILL: c_int = 9;
const SIGTERM: c_int = 15;
const SIGCHLD: c_int = 17;
const PR_SET_PDEATHSIG: c_int = 1;
const SIG_UNBLOCK: c_int = 1;
const WATCHED_SIGNALS: [c_int; 4] = [SIGHUP, SIGINT, SIGTERM, SIGCHLD];
const SYS_PIDFD_SEND_SIGNAL: c_long = 424;
const SYS_PIDFD_OPEN: c_long = 434;
const ESRCH: i32 = 3;
const ENOSYS: i32 = 38;

// Both musl and glibc represent a userspace sigset_t with 128 bytes.
#[repr(C)]
struct SignalSet([c_ulong; 128 / std::mem::size_of::<c_ulong>()]);

extern "C" {
    fn __errno_location() -> *mut c_int;
    fn geteuid() -> u32;
    fn getppid() -> c_int;
    fn kill(pid: c_int, sig: c_int) -> c_int;
    fn prctl(option: c_int, ...) -> c_int;
    fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
    fn sigemptyset(set: *mut SignalSet) -> c_int;
    fn sigaddset(set: *mut SignalSet, sig: c_int) -> c_int;
    fn sigprocmask(how: c_int, set: *const SignalSet, old_set: *mut SignalSet) -> c_int;
    fn syscall(number: c_long, ...) -> c_long;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
}

static STOP_SIGNAL: AtomicI32 = AtomicI32::new(0);
static WAKE_FD: AtomicI32 = AtomicI32::new(-1);

fn log(start: Instant, message: std::fmt::Arguments<'_>) {
    let _ = writeln!(
        io::stderr().lock(),
        "supervisor: t_ms={} {}",
        start.elapsed().as_millis(),
        message
    );
}

fn set_parent_death_signal(sig: c_int) -> io::Result<()> {
    // Linux prctl's variadic arguments have the width of unsigned long.
    let result = unsafe {
        prctl(
            PR_SET_PDEATHSIG,
            sig as c_ulong,
            0 as c_ulong,
            0 as c_ulong,
            0 as c_ulong,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

extern "C" fn wake_waiter(sig: c_int) {
    if sig != SIGCHLD {
        let _ = STOP_SIGNAL.compare_exchange(0, sig, Ordering::Relaxed, Ordering::Relaxed);
    }
    let fd = WAKE_FD.load(Ordering::Relaxed);
    if fd >= 0 {
        let byte = 0_u8;
        // Signal handlers cannot use Rust I/O. The write end is nonblocking.
        // If it is full the read end is already readable.
        unsafe {
            let errno = __errno_location();
            let saved = *errno;
            write(fd, (&byte as *const u8).cast(), 1);
            *errno = saved;
        }
    }
}

struct SignalEvents {
    reader: UnixStream,
    _writer: UnixStream,
}

impl SignalEvents {
    fn install() -> io::Result<Self> {
        let (reader, writer) = UnixStream::pair()?;
        writer.set_nonblocking(true)?;
        let events = Self {
            reader,
            _writer: writer,
        };
        WAKE_FD.store(events._writer.as_raw_fd(), Ordering::Relaxed);
        let mut signal_set = SignalSet([0; 128 / std::mem::size_of::<c_ulong>()]);
        if unsafe { sigemptyset(&mut signal_set) } != 0 {
            return Err(io::Error::last_os_error());
        }
        for sig in WATCHED_SIGNALS {
            if unsafe { sigaddset(&mut signal_set, sig) } != 0
                || unsafe { signal(sig, wake_waiter) } == usize::MAX
            {
                return Err(io::Error::last_os_error());
            }
        }
        if unsafe { sigprocmask(SIG_UNBLOCK, &signal_set, std::ptr::null_mut()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let parent = unsafe { getppid() };
        set_parent_death_signal(SIGTERM)?;
        if parent <= 1 || unsafe { getppid() } != parent {
            STOP_SIGNAL.store(SIGTERM, Ordering::Relaxed);
        }
        Ok(events)
    }

    fn wait(&mut self) -> io::Result<()> {
        match self.reader.read(&mut [0; 64]) {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(()),
            Err(error) => Err(error),
        }
    }
}

impl Drop for SignalEvents {
    fn drop(&mut self) {
        WAKE_FD.store(-1, Ordering::Relaxed);
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    // Path equality normalizes trailing slashes and internal dot components.
    left.as_os_str().as_bytes() == right.as_os_str().as_bytes()
}

fn validate_root(root: &Path, required: bool) -> io::Result<()> {
    if !same_path(root, Path::new(ENGINE_ROOT)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid engine root",
        ));
    }
    match fs::symlink_metadata(root) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "engine root is not a directory",
        )),
        Err(error) if !required && error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn numeric_pid(name: &OsStr) -> Option<c_int> {
    if !name.as_bytes().iter().all(u8::is_ascii_digit) {
        return None;
    }
    let pid: c_int = name.to_str()?.parse().ok()?;
    (pid > 1).then_some(pid)
}

fn gone(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(ESRCH)
}

fn root_matches(link: &Path, root: &Path) -> io::Result<bool> {
    match fs::read_link(link) {
        Ok(target) => Ok(same_path(&target, root)),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

fn matching_pids(root: &Path) -> io::Result<Vec<c_int>> {
    let mut pids = Vec::new();
    for entry in fs::read_dir("/proc")? {
        let entry = entry?;
        if let Some(pid) = numeric_pid(&entry.file_name()) {
            if pid as u32 != process::id() && root_matches(&entry.path().join("root"), root)? {
                pids.push(pid);
            }
        }
    }
    Ok(pids)
}

// Bind the signal to this process on kernels that support pidfds. On older
// Kobo kernels the proc descriptor anchors the last root check to the same
// process, even if its numeric PID has already been recycled before the check.
fn open_pidfd(pid: c_int) -> io::Result<Option<File>> {
    let fd = unsafe { syscall(SYS_PIDFD_OPEN, pid as c_long, 0 as c_long) };
    if fd >= 0 {
        return Ok(Some(unsafe { File::from_raw_fd(fd as c_int) }));
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ENOSYS) {
        Ok(None)
    } else {
        Err(error)
    }
}

fn signal_if_matching(pid: c_int, root: &Path, sig: c_int) -> io::Result<()> {
    let pidfd = match open_pidfd(pid) {
        Ok(pidfd) => pidfd,
        Err(error) if gone(&error) => return Ok(()),
        Err(error) => return Err(error),
    };
    let proc_dir = match File::open(Path::new("/proc").join(pid.to_string())) {
        Ok(directory) => directory,
        Err(error) if gone(&error) => return Ok(()),
        Err(error) => return Err(error),
    };
    let link = PathBuf::from(format!("/proc/self/fd/{}/root", proc_dir.as_raw_fd()));
    if !root_matches(&link, root)? {
        return Ok(());
    }
    let result = match pidfd {
        Some(ref fd) => unsafe {
            syscall(
                SYS_PIDFD_SEND_SIGNAL,
                fd.as_raw_fd() as c_long,
                sig as c_long,
                std::ptr::null::<c_void>(),
                0 as c_long,
            ) as c_int
        },
        None => unsafe { kill(pid, sig) },
    };
    if result == 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if gone(&error) {
        Ok(())
    } else {
        Err(error)
    }
}

fn wait_for_workers(root: &Path, sig: c_int) -> io::Result<bool> {
    let deadline = Instant::now() + GRACE_PERIOD;
    let mut signaled = HashSet::new();
    loop {
        let pids = matching_pids(root)?;
        if pids.is_empty() {
            return Ok(true);
        }
        for pid in pids {
            if signaled.insert(pid) {
                signal_if_matching(pid, root, sig)?;
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(false);
        }
        thread::sleep(remaining.min(POLL_INTERVAL));
    }
}

fn cleanup_workers(root: &Path, graceful: bool) -> io::Result<bool> {
    if graceful && wait_for_workers(root, SIGTERM)? {
        return Ok(true);
    }
    wait_for_workers(root, SIGKILL)
}

fn start_guard(guard: &Path, root: &Path, args: &[&OsStr]) -> io::Result<Child> {
    let supervisor = process::id() as c_int;
    let mut command = Command::new(guard);
    command.arg(root).args(args).process_group(0);
    // The guard inherits the environment and descriptors for its own
    // sanitization. Linux clears this parent-death signal when it drops
    // credentials; after that the chroot scan handles orphaned workers.
    unsafe {
        command.pre_exec(move || {
            set_parent_death_signal(SIGKILL)?;
            if getppid() != supervisor {
                return Err(io::Error::from_raw_os_error(ESRCH));
            }
            Ok(())
        });
    }
    command.spawn()
}

fn wait_for_guard(child: &mut Child, events: &mut SignalEvents) -> io::Result<Option<ExitStatus>> {
    while STOP_SIGNAL.load(Ordering::Relaxed) == 0 {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        events.wait()?;
    }
    Ok(None)
}

fn stop_guard(child: &mut Child) -> io::Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    // Only the supervisor reaps this child. Its PID still belongs to the
    // child here, including if it has just exited and is a zombie.
    unsafe { kill(child.id() as c_int, SIGTERM) };
    let deadline = Instant::now() + GRACE_PERIOD;
    while Instant::now() < deadline {
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        thread::sleep(POLL_INTERVAL);
    }
    child.kill()?;
    let deadline = Instant::now() + GRACE_PERIOD;
    while Instant::now() < deadline {
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        thread::sleep(POLL_INTERVAL);
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "guard still running",
    ))
}

fn finish_interrupted(root: &Path, start: Instant, child: Option<&mut Child>) -> i32 {
    let sig = STOP_SIGNAL.load(Ordering::Relaxed);
    log(start, format_args!("stopping signal={sig}"));
    if let Some(child) = child {
        if let Err(error) = stop_guard(child) {
            log(start, format_args!("could not stop guard: {error}"));
        }
    }
    // Parent death can leave no shell to run the normal exit cleanup.
    match cleanup_workers(root, false) {
        Ok(true) => (),
        Ok(false) => log(start, format_args!("browser processes still running")),
        Err(error) => log(
            start,
            format_args!("could not clean up browser processes: {error}"),
        ),
    }
    128 + sig
}

fn status_code(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

fn next_switch_count(previous: u32, elapsed: Duration) -> u32 {
    if elapsed >= SWITCH_INTERVAL {
        1
    } else {
        previous + 1
    }
}

fn run(guard: &Path, root: &Path, initial_args: &[&OsStr], start: Instant) -> i32 {
    let mut events = match SignalEvents::install() {
        Ok(events) => events,
        Err(error) => {
            log(start, format_args!("signal setup failed: {error}"));
            return REFUSED;
        }
    };
    let mut switches = 0;
    loop {
        if STOP_SIGNAL.load(Ordering::Relaxed) != 0 {
            return finish_interrupted(root, start, None);
        }
        let started = Instant::now();
        let args = if switches == 0 {
            initial_args
        } else {
            &[OsStr::new("--resume")]
        };
        log(start, format_args!("guard-start resumed={}", switches != 0));
        let mut child = match start_guard(guard, root, args) {
            Ok(child) => child,
            Err(error) => {
                log(start, format_args!("could not start guard: {error}"));
                return match error.kind() {
                    io::ErrorKind::NotFound => 127,
                    io::ErrorKind::PermissionDenied => 126,
                    _ => REFUSED,
                };
            }
        };
        let status = match wait_for_guard(&mut child, &mut events) {
            Ok(Some(status)) => status_code(status),
            Ok(None) => return finish_interrupted(root, start, Some(&mut child)),
            Err(error) => {
                log(start, format_args!("could not wait for guard: {error}"));
                if let Err(error) = stop_guard(&mut child) {
                    log(start, format_args!("could not stop guard: {error}"));
                }
                return REFUSED;
            }
        };
        let elapsed = started.elapsed();
        log(
            start,
            format_args!(
                "guard-exit code={status} elapsed_ms={}",
                elapsed.as_millis()
            ),
        );
        if STOP_SIGNAL.load(Ordering::Relaxed) != 0 {
            return finish_interrupted(root, start, None);
        }
        if status != SWITCH_REQUESTED {
            return status;
        }
        switches = next_switch_count(switches, elapsed);
        if switches > MAX_RAPID_SWITCHES {
            log(start, format_args!("too many rapid browser switches"));
            return SWITCH_FAILED;
        }
        let cleaning = Instant::now();
        match cleanup_workers(root, true) {
            Ok(true) => log(
                start,
                format_args!(
                    "switch-cleanup elapsed_ms={}",
                    cleaning.elapsed().as_millis()
                ),
            ),
            Ok(false) => {
                log(start, format_args!("old browser processes still running"));
                return SWITCH_FAILED;
            }
            Err(error) => {
                log(
                    start,
                    format_args!("could not clean up old browser processes: {error}"),
                );
                return SWITCH_FAILED;
            }
        }
    }
}

fn privileged_root(root: &Path, required: bool) -> io::Result<()> {
    validate_root(root, required)?;
    if unsafe { geteuid() } != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "root required",
        ));
    }
    Ok(())
}

fn main() {
    let start = Instant::now();
    let args: Vec<_> = env::args_os().skip(1).collect();
    let args: Vec<_> = args.iter().map(|arg| arg.as_os_str()).collect();
    let status = match args.as_slice() {
        [mode, guard, root, args @ ..]
            if *mode == "run"
                && (args.len() <= 1 || (args.len() == 2 && args[0] == "--ui-test")) =>
        {
            let guard = Path::new(guard);
            let root = Path::new(root);
            let checked = privileged_root(root, true).and_then(|()| {
                if guard.is_absolute() {
                    Ok(())
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "guard path must be absolute",
                    ))
                }
            });
            match checked {
                Ok(()) => run(guard, root, args, start),
                Err(error) => {
                    log(start, format_args!("run refused: {error}"));
                    REFUSED
                }
            }
        }
        [mode, root] if *mode == "cleanup" => {
            let root = Path::new(root);
            match privileged_root(root, false).and_then(|()| cleanup_workers(root, false)) {
                Ok(true) => 0,
                Ok(false) => {
                    log(start, format_args!("browser processes still running"));
                    SWITCH_FAILED
                }
                Err(error) => {
                    log(start, format_args!("cleanup failed: {error}"));
                    REFUSED
                }
            }
        }
        [mode, root] if *mode == "scan" && Path::new(root).is_absolute() => {
            match matching_pids(Path::new(root)).and_then(|mut pids| {
                pids.sort_unstable();
                let mut stdout = io::stdout().lock();
                for pid in pids {
                    writeln!(stdout, "{pid}")?;
                }
                Ok(())
            }) {
                Ok(()) => 0,
                Err(error) => {
                    log(start, format_args!("scan failed: {error}"));
                    REFUSED
                }
            }
        }
        _ => {
            log(start, format_args!("usage: kosurf-supervisor run ABS_GUARD ROOT [address] | cleanup ROOT | scan ROOT"));
            REFUSED
        }
    };
    process::exit(status);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_the_exact_root() {
        let root = Path::new(ENGINE_ROOT);
        assert!(same_path(root, root));
        for path in [
            "/",
            "/tmp/kosurf-webkit/",
            "/tmp/kosurf-webkit/.",
            "/tmp/kosurf-webkit (deleted)",
            "/tmp/kosurf-webkit-other",
        ] {
            assert!(!same_path(Path::new(path), root));
            assert!(validate_root(Path::new(path), false).is_err());
        }
    }

    #[test]
    fn scans_only_positive_numeric_process_entries() {
        assert_eq!(numeric_pid(OsStr::new("21")), Some(21));
        for name in ["", "0", "1", "-21", "+21", "21x", "self", "99999999999"] {
            assert_eq!(numeric_pid(OsStr::new(name)), None);
        }
    }

    #[test]
    fn resets_rapid_switches_after_ten_seconds() {
        assert_eq!(next_switch_count(4, Duration::from_millis(9999)), 5);
        assert_eq!(next_switch_count(4, Duration::from_secs(10)), 1);
    }
}
