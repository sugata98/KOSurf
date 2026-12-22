// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::ffi::{c_int, c_long, c_short, c_ulong, OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const LIGHT_ACTUAL: &str = "/sys/class/backlight/mxc_msp430.0/actual_brightness";
const LIGHT_SETTING: &str = "/sys/class/backlight/mxc_msp430.0/brightness";
const BATTERY: &str = "/sys/class/power_supply/bd71827_bat/status";
const POWER_FLAG: &str = "/sys/power/state-extended";
const POWER_STATE: &str = "/sys/power/state";
const RETRY: Duration = Duration::from_secs(15);
const REFUSED_RETRY: Duration = Duration::from_secs(3);
const MAX_UNEXPECTED: u32 = 20;
const SIGWINCH: c_int = 28;
const SIGUSR2: c_int = 12;

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: c_short,
    revents: c_short,
}

extern "C" {
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    fn kill(pid: c_int, signal: c_int) -> c_int;
    fn sync();
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
}

fn say(message: &str) {
    println!("power: {message}");
    let _ = io::stdout().flush();
}

fn read_line(path: impl AsRef<Path>, limit: usize) -> io::Result<Vec<u8>> {
    let mut value = vec![0; limit];
    let count = File::open(path)?.read(&mut value)?;
    value.truncate(count);
    if let Some(index) = value.iter().position(|&byte| byte == b'\n' || byte == 0) {
        value.truncate(index);
    }
    Ok(value)
}

fn write_value(path: &str, value: &[u8]) -> io::Result<()> {
    let count = OpenOptions::new().write(true).open(path)?.write(value)?;
    if count == value.len() {
        Ok(())
    } else {
        Err(io::Error::from(io::ErrorKind::WriteZero))
    }
}

fn power_key(event: &[u8]) -> Option<i32> {
    let fields = 2 * size_of::<c_long>();
    let kind = u16::from_ne_bytes(event[fields..fields + 2].try_into().unwrap());
    let code = u16::from_ne_bytes(event[fields + 2..fields + 4].try_into().unwrap());
    let value = i32::from_ne_bytes(event[fields + 4..fields + 8].try_into().unwrap());
    (kind == 1 && code == 116 && value != 2).then_some(value)
}

use std::mem::size_of;

struct Button(File);

impl Button {
    fn event(&mut self, deadline: Option<Instant>) -> Option<i32> {
        const EVENT_SIZE: usize = 2 * size_of::<c_long>() + 8;
        loop {
            let timeout = match deadline {
                Some(deadline) => {
                    let remaining = deadline.checked_duration_since(Instant::now())?;
                    remaining.as_millis().max(1) as c_int
                }
                None => -1,
            };
            let mut fd = PollFd {
                fd: self.0.as_raw_fd(),
                events: 1,
                revents: 0,
            };
            let ready = unsafe { poll(&mut fd, 1, timeout) };
            if ready < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            if ready <= 0 || fd.revents & 1 == 0 {
                return None;
            }
            let mut event = [0; EVENT_SIZE];
            match self.0.read(&mut event) {
                Ok(EVENT_SIZE) => {
                    if let Some(value) = power_key(&event) {
                        return Some(value);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                _ => return None,
            }
        }
    }

    fn pressed_within(&mut self, duration: Duration) -> bool {
        let deadline = Some(Instant::now() + duration);
        while let Some(value) = self.event(deadline) {
            if value == 1 {
                return true;
            }
        }
        false
    }
}

fn browser(root: &Path) -> Option<c_int> {
    fs::read_dir("/proc").ok()?.flatten().find_map(|entry| {
        let pid = entry.file_name().to_str()?.parse::<c_int>().ok()?;
        let path = entry.path();
        if pid > 1
            && fs::read_link(path.join("root")).ok()?.as_os_str() == root.as_os_str()
            && read_line(path.join("comm"), 31).ok()? == b"kosurf-wpe"
        {
            Some(pid)
        } else {
            None
        }
    })
}

fn charging() -> bool {
    read_line(BATTERY, 31).map_or(true, |status| status != b"Discharging")
}

fn wifi_up(interface: Option<&OsStr>) -> bool {
    let Some(interface) =
        interface.filter(|name| !name.is_empty() && !name.as_bytes().contains(&b'/'))
    else {
        return false;
    };
    let path = Path::new("/sys/class/net").join(interface).join("flags");
    read_line(path, 31)
        .ok()
        .and_then(|flags| {
            let flags = std::str::from_utf8(&flags).ok()?;
            u32::from_str_radix(flags.strip_prefix("0x").unwrap_or(flags), 16).ok()
        })
        .is_some_and(|flags| flags & 1 != 0)
}

fn wifi_script(directory: Option<&Path>, script: &str) -> Option<Command> {
    let mut command = Command::new("/bin/sh");
    command
        .arg(script)
        .current_dir(directory?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Some(command)
}

fn signal(pid: c_int, value: c_int) {
    unsafe { kill(pid, value) };
}

fn sleep_until_woken(
    button: &mut Button,
    pid: c_int,
    interface: Option<&OsStr>,
    kodir: Option<&Path>,
) {
    signal(pid, SIGWINCH);
    say("going to sleep");
    if button.pressed_within(Duration::from_millis(1500)) {
        say("awake");
        signal(pid, SIGUSR2);
        return;
    }

    let light = read_line(LIGHT_ACTUAL, 15)
        .ok()
        .filter(|value| !value.is_empty() && value != b"0");
    if light.is_some() {
        let _ = write_value(LIGHT_SETTING, b"0");
    }

    let wifi = wifi_up(interface);
    if wifi {
        say("turning Wi-Fi off");
        for script in ["./release-ip.sh", "./disable-wifi.sh"] {
            if let Some(mut command) = wifi_script(kodir, script) {
                let _ = command.status();
            }
        }
    }

    let mut unexpected = 0;
    let mut refused = 0;
    let mut said_charging = false;
    loop {
        if charging() {
            if !said_charging {
                say("charging: not suspending while plugged in");
                said_charging = true;
            }
            if button.pressed_within(RETRY) {
                break;
            }
            continue;
        }
        if write_value(POWER_FLAG, b"1").is_err() {
            say("the kernel refused to flag its subsystems; trying again");
            if button.pressed_within(RETRY) {
                break;
            }
            continue;
        }
        // Leave the same interval as Nickel and KOReader between the two writes.
        if button.pressed_within(Duration::from_secs(2)) {
            let _ = write_value(POWER_FLAG, b"0");
            break;
        }
        unsafe { sync() };
        // The charger may have been connected while we waited or synced.
        if charging() {
            let _ = write_value(POWER_FLAG, b"0");
            continue;
        }
        let slept = write_value(POWER_STATE, b"mem").is_ok();
        let _ = write_value(POWER_FLAG, b"0");
        thread::sleep(Duration::from_millis(100));
        if !slept {
            say("the kernel refused to suspend; trying again");
            refused += 1;
            if button.pressed_within(if refused <= 3 { REFUSED_RETRY } else { RETRY }) {
                break;
            }
        } else if button.event(Some(Instant::now() + RETRY)).is_some() {
            break;
        } else {
            unexpected += 1;
            if unexpected > MAX_UNEXPECTED {
                say("woke up too many times without the button; staying awake");
                button.event(None);
                break;
            }
            say("woke up without the button; going back to sleep");
        }
    }

    say("awake");
    if let Some(value) = light {
        let _ = write_value(LIGHT_SETTING, &value);
    }
    signal(pid, SIGUSR2);
    if wifi {
        say("turning Wi-Fi back on");
        if let Some(mut command) = wifi_script(kodir, "./restore-wifi-async.sh") {
            let _ = command.spawn();
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        eprintln!("usage: kosurf-wpe-power ENGINE_ROOT POWER_DEVICE [KOREADER_DIR]");
        return ExitCode::from(2);
    }
    let root = PathBuf::from(&args[0]);
    let kodir = args.get(2).map(Path::new).filter(|path| path.is_absolute());
    let mut button = match File::open(&args[1]) {
        Ok(file) => Button(file),
        Err(error) => {
            eprintln!("kosurf-wpe-power: power button: {error}");
            return ExitCode::FAILURE;
        }
    };

    let interface = env::var_os("INTERFACE");
    let label = interface
        .as_deref()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| OsStr::new("unknown (left alone)"));
    println!("power: ready, Wi-Fi interface {}", label.to_string_lossy());
    let _ = io::stdout().flush();
    loop {
        match button.event(None) {
            Some(1) => {
                if let Some(pid) = browser(&root) {
                    sleep_until_woken(&mut button, pid, interface.as_deref(), kodir);
                }
            }
            Some(_) => {}
            None => thread::sleep(Duration::from_millis(100)),
        }
        // Reap the asynchronous restore script without blocking the button.
        while unsafe { waitpid(-1, std::ptr::null_mut(), 1) } > 0 {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_power_press_and_release_but_ignores_repeats() {
        let fields = 2 * size_of::<c_long>();
        let mut event = [0; 2 * size_of::<c_long>() + 8];
        event[fields..fields + 2].copy_from_slice(&1u16.to_ne_bytes());
        event[fields + 2..fields + 4].copy_from_slice(&116u16.to_ne_bytes());
        for (value, expected) in [(0i32, Some(0)), (1, Some(1)), (2, None)] {
            event[fields + 4..].copy_from_slice(&value.to_ne_bytes());
            assert_eq!(power_key(&event), expected);
        }
        event[fields + 2..fields + 4].copy_from_slice(&115u16.to_ne_bytes());
        assert_eq!(power_key(&event), None);
    }
}
