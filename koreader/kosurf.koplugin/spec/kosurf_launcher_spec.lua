-- Copyright (C) 2026 Sugata Roy
-- SPDX-License-Identifier: GPL-3.0-or-later
--
-- Tests for kosurf_launcher.lua, without KOReader. Run from the plugin
-- folder:  luajit spec/kosurf_launcher_spec.lua

package.path = "./?.lua;" .. package.path
local L = require("kosurf_launcher")

local failures, count = 0, 0
local function check(name, got, want)
    count = count + 1
    if got ~= want then
        failures = failures + 1
        print(("FAIL %s\n  got:  %s\n  want: %s"):format(name, tostring(got), tostring(want)))
    end
end

local redirect = "https://claude.ai/api/challenge_redirect?to=example"
check("stored redirect", L.resume_url(redirect), "https://claude.ai/login")
check("wake redirect", L.parse_handoff("reason=sleep\nurl=" .. redirect).url, "https://claude.ai/login")
check("no previous page", L.resume_url(nil), nil)
check("no query redirect", L.resume_url("https://claude.ai/api/challenge_redirect"), "https://claude.ai/login")
local other = "https://claude.ai.example.org/api/challenge_redirect?to=abc"
check("different host unchanged", L.resume_url(other), other)

-- Shell quoting survives anything a page address can hold.
check("quote plain", L.quote("https://a.b/c"), "'https://a.b/c'")
check("quote apostrophe", L.quote("a'b"), [['a'\''b']])
check("quote expansion", L.quote("$(reboot)`x`;&|"), "'$(reboot)`x`;&|'")

check("degrees 0", L.degrees(0), 0)
check("degrees 1", L.degrees(1), 90)
check("degrees 3", L.degrees(3), 270)
check("degrees odd", L.degrees("x"), 0)
check("degrees wrap", L.degrees(5), 90)

check("address bare", L.address("  claude.ai/public/artifacts/x "), "https://claude.ai/public/artifacts/x")
check("address scheme kept", L.address("http://example.com"), "http://example.com")
check("address file", L.address("file:///mnt/onboard/kosurf/a.html"), "file:///mnt/onboard/kosurf/a.html")
check("address empty", L.address("   "), nil)
check("address spaces inside", L.address("two words"), nil)

check("Libra Colour touch", L.command("/k", nil, 1, {
    touch_switch_xy = true, touch_mirrored_y = true,
}), "KOSURF_TOUCH=swap,mirror-y KOSURF_ROTATION=90 sh '/k/kosurf.sh'")
check("command library", L.command("/k", nil, 0), "KOSURF_ROTATION=0 sh '/k/kosurf.sh'")
check("command url", L.command("/mnt/onboard/.adds/kosurf", "https://x.y/a'b", 1),
      [[KOSURF_ROTATION=90 sh '/mnt/onboard/.adds/kosurf/kosurf.sh' 'https://x.y/a'\''b']])

check("command data elsewhere", L.command("/k/webkit", nil, 0, nil, "/d/it's"),
      [[KOSURF_DATA='/d/it'\''s' KOSURF_ROTATION=0 sh '/k/webkit/kosurf.sh']])
check("command data inside", L.command("/k", nil, 0, nil, "/k/data"),
      "KOSURF_ROTATION=0 sh '/k/kosurf.sh'")

check("exit 5.1 ok", L.exit_code(0), 0)
check("exit 5.1 status", L.exit_code(3 * 256), 3)
check("exit 5.2 ok", L.exit_code(true, "exit", 0), 0)
check("exit 5.2 fail", L.exit_code(nil, "exit", 127), 127)

local note = L.parse_handoff("reason=sleep\nurl=https://claude.ai/x?y=1#z\n")
check("handoff reason", note.reason, "sleep")
check("handoff url", note.url, "https://claude.ai/x?y=1#z")
note = L.parse_handoff("reason=reboot\nurl=javascript\nnoise\n")
check("handoff bad reason", note.reason, nil)
check("handoff bad url", note.url, nil)
check("handoff none", next(L.parse_handoff(nil)), nil)

-- Handing input over and back, with a stand-in for KOReader's Input.
local log = {}
local input = { opened_devices = {
    ["/dev/input/event0"] = 10, ["/dev/input/event1"] = 11, ["fake_events"] = 12,
} }
function input:close(path) table.insert(log, "close " .. path); self.opened_devices[path] = nil end
local next_fd = 20
function input:open(path)
    if path == "/dev/input/event9" then error("no such device") end
    table.insert(log, "open " .. path); next_fd = next_fd + 1
    self.opened_devices[path] = next_fd; return next_fd
end
local device = { ntx_fd = 10 }

-- Tests use made-up descriptors: say what each points at.
local targets = { [10] = "/dev/input/event0", [11] = "/dev/input/event1",
                  [12] = "pipe:[4021]" }
L.fd_target = function(fd) return targets[fd] end

local released = L.release_input(input, device)
check("released count", #released, 2)
check("released order", log[1] .. "|" .. log[2], "close /dev/input/event0|close /dev/input/event1")
check("kept internal", input.opened_devices["fake_events"], 12)
check("ntx noted", released[1].ntx, true)

local failed = L.reacquire_input(input, device, released)
check("reopened", #failed, 0)
check("ntx updated", device.ntx_fd, 21)
check("touch reopened", input.opened_devices["/dev/input/event1"], 22)

failed = L.reacquire_input(input, device, { { path = "/dev/input/event9" } })
check("reopen failure reported", failed[1], "/dev/input/event9")

-- A device path whose descriptor is really KOReader's USB event pipe (the
-- bug that left KOReader deaf to USB) is never closed.
log = {}
local tangled = {
    opened_devices = { ["/dev/input/event2"] = 12, fake_events = 12 },
    close = function(_, path) table.insert(log, "close " .. path) end,
}
local kept = L.release_input(tangled, device)
check("pipe not released", #kept, 0)
check("pipe not closed", #log, 0)
check("usb events intact", L.usb_events_intact(tangled), true)
targets[12] = "/dev/input/event2"
check("usb events lost", L.usb_events_intact(tangled), false)
targets[12] = nil
check("usb events unknown", L.usb_events_intact(tangled), true)
check("no usb pipe", L.usb_events_intact({ opened_devices = {} }), true)

local none, why = L.release_input({}, device)
check("unknown layout", none, nil)
check("unknown layout reason", why, "unknown input layout")

print(("%d checks, %d failed"):format(count, failures))
os.exit(failures == 0 and 0 or 1)
