-- Copyright (C) 2026 Sugata Roy
-- SPDX-License-Identifier: GPL-3.0-or-later
--
-- The parts of the KOSurf launcher that do not need KOReader's interface:
-- building the command, handing the input devices over and back, and
-- reading the note KOSurf leaves when it closes. Kept apart so they can be
-- tested on a computer (spec/kosurf_launcher_spec.lua).

local Launcher = {}

Launcher.DEFAULT_DIR = "/mnt/onboard/.adds/kosurf"
-- kosurf.sh (WebKit) when it gives up switching to or from the artifact
-- view: browsing had started, unlike the guard's refusal (125).
Launcher.SWITCH_FAILED = 3
-- KOSurf built on WebKit comes inside the plugin's own folder, in webkit/.
-- This folder holds its data (profile and log), so that replacing the plugin
-- keeps them. Up to Beta 2 the engine was installed here too.
Launcher.WEBKIT_DIR = "/mnt/onboard/.adds/kosurf-webkit"

-- One shell word, whatever the text holds.
function Launcher.quote(text)
    return "'" .. tostring(text):gsub("'", "'\\''") .. "'"
end

-- KOReader counts rotation in quarter turns clockwise (0 to 3); KOSurf in
-- degrees.
function Launcher.degrees(rotation_mode)
    local mode = tonumber(rotation_mode) or 0
    return (math.floor(mode) % 4) * 90
end

-- What the user typed, made into an address: a scheme is added when there
-- is none; nothing that is only spaces.
function Launcher.address(text)
    if type(text) ~= "string" then return nil end
    text = text:match("^%s*(.-)%s*$")
    if text == "" or text:find("%s") then return nil end
    if not text:find("^%a[%w+.-]*:") then
        text = "https://" .. text
    end
    return text
end

-- The command that runs KOSurf and waits for it. `url` may be nil (the
-- library). `data` is where it keeps its data, when that isn't dir/data.
function Launcher.command(dir, url, rotation_mode, device, data)
    local parts = {
        "KOSURF_ROTATION=" .. Launcher.degrees(rotation_mode),
        "sh", Launcher.quote(dir .. "/kosurf.sh"),
    }
    if device and device.touch_switch_xy ~= nil then
        local flags = { device.touch_switch_xy and "swap" or "noswap" }
        if device.touch_mirrored_x then table.insert(flags, "mirror-x") end
        if device.touch_mirrored_y then table.insert(flags, "mirror-y") end
        table.insert(parts, 1, "KOSURF_TOUCH=" .. table.concat(flags, ","))
    end
    if data and data ~= dir .. "/data" then
        table.insert(parts, 1, "KOSURF_DATA=" .. Launcher.quote(data))
    end
    if url then
        table.insert(parts, Launcher.quote(url))
    end
    return table.concat(parts, " ")
end

-- os.execute returns differently in Lua 5.1/LuaJIT (a number) and 5.2+
-- (ok, "exit", code). Gives the exit code.
function Launcher.exit_code(a, _, c)
    if type(a) == "number" then
        -- 5.1 gives the raw wait status.
        if a > 255 then return math.floor(a / 256) end
        return a
    end
    if a == true then return 0 end
    return tonumber(c) or 1
end

-- A verification redirect is temporary. Resume from the ordinary login
-- page so the site can decide whether a new check is needed.
function Launcher.resume_url(url)
    if type(url) ~= "string" then return nil end
    local path = url:match("^[^?#]+")
    if path and path:lower():match("^https://claude%.ai/api/challenge_redirect/?$") then
        return "https://claude.ai/login"
    end
    return url
end

-- The note KOSurf leaves in data/handoff: "reason=sleep" or "reason=exit",
-- and the page you were on as "url=...".
function Launcher.parse_handoff(text)
    local note = {}
    if type(text) ~= "string" then return note end
    for line in text:gmatch("[^\n]+") do
        local key, value = line:match("^(%a+)=(.*)$")
        if key == "reason" and (value == "sleep" or value == "exit") then
            note.reason = value
        elseif key == "url" and value:find("^%a[%w+.-]*:") then
            note.url = Launcher.resume_url(value)
        end
    end
    return note
end

-- What a descriptor of this process points at ("/dev/input/event1",
-- "pipe:[123]"), or nil. Used so the hand-over never closes anything but a
-- real input device: KOReader's USB events arrive through a pipe in the
-- same list, and closing it leaves KOReader deaf to USB until it restarts.
local function fd_target(fd)
    if type(fd) ~= "number" then return nil end
    local ok, ffi = pcall(require, "ffi")
    if not ok then return nil end
    pcall(ffi.cdef, "long readlink(const char *path, char *buf, unsigned long size);")
    local buf = ffi.new("char[256]")
    local n = tonumber(ffi.C.readlink("/proc/self/fd/" .. fd, buf, 255))
    if not n or n <= 0 then return nil end
    return ffi.string(buf, n)
end
Launcher.fd_target = fd_target

-- True if KOReader's USB event pipe is still open, or if this KOReader has
-- none to check.
function Launcher.usb_events_intact(input)
    local opened = input and input.opened_devices
    local fd = type(opened) == "table" and opened.fake_events
    if not fd then return true end
    local target = Launcher.fd_target(fd)
    return target == nil or target:find("^pipe:") ~= nil
end

-- KOReader keeps its input devices grabbed, so nothing else receives a
-- touch or a button. Close the real devices (not its internal ones) so
-- KOSurf can open them, and remember them to reopen afterwards. Returns
-- nil and a reason if this KOReader keeps its devices some other way.
function Launcher.release_input(input, device)
    local opened = input and input.opened_devices
    if type(opened) ~= "table" then
        return nil, "unknown input layout"
    end
    local released = {}
    for path, fd in pairs(opened) do
        local target = type(path) == "string" and path:find("^/dev/input/")
                       and Launcher.fd_target(fd)
        if target and target:find("^/dev/input/") then
            table.insert(released, {
                path = path,
                ntx = device ~= nil and device.ntx_fd ~= nil and device.ntx_fd == fd,
            })
        end
    end
    table.sort(released, function(a, b) return a.path < b.path end)
    for _, entry in ipairs(released) do
        input:close(entry.path)
    end
    return released
end

-- Opens the devices again, as KOReader had them. Returns the paths that
-- could not be opened.
function Launcher.reacquire_input(input, device, released)
    local failed = {}
    for _, entry in ipairs(released or {}) do
        local ok, fd = pcall(input.open, input, entry.path)
        if ok and fd then
            if entry.ntx and device then device.ntx_fd = fd end
        else
            table.insert(failed, entry.path)
        end
    end
    return failed
end

return Launcher
