-- Copyright (C) 2026 Sugata Roy
-- SPDX-License-Identifier: GPL-3.0-or-later
--
-- KOSurf in KOReader's Tools menu. KOReader hands KOSurf the screen and the
-- buttons, waits while you browse, and takes them back when KOSurf closes.
-- The power button puts the Kobo to sleep. The WebKit engine stays open and
-- wakes on its page; the Chromium engine closes, the Kobo sleeps as usual,
-- and KOSurf reopens on the same page when it wakes.

local Device = require("device")
local InfoMessage = require("ui/widget/infomessage")
local InputDialog = require("ui/widget/inputdialog")
local NetworkMgr = require("ui/network/manager")
local UIManager = require("ui/uimanager")
local WidgetContainer = require("ui/widget/container/widgetcontainer")
local lfs = require("libs/libkoreader-lfs")
local logger = require("logger")
local _ = require("gettext")
local ffiUtil = require("ffi/util")
local T = ffiUtil.template

local Launcher = require("kosurf_launcher")

local Kosurf = WidgetContainer:extend{
    name = "kosurf",
    is_doc_only = false,
}

function Kosurf:init()
    self.settings = G_reader_settings:readSetting("kosurf", {})
    local resume = Launcher.resume_url(self.settings.last_url)
    if resume ~= self.settings.last_url then
        self.settings.last_url = resume
        self:save()
    end
    self.ui.menu:registerToMainMenu(self)
end

local function file(path)
    return lfs.attributes(path, "mode") == "file"
end

-- Each engine's folder holds kosurf.sh and either the Chromium browser
-- (kosurf) or the whole WebKit engine: its image and the guard that starts
-- it. A half-copied WebKit folder doesn't count as installed.
local function installed(dir)
    return file(dir .. "/kosurf.sh")
        and (file(dir .. "/kosurf")
             or (file(dir .. "/engine.img") and file(dir .. "/kosurf-wpe-guard")
                 and file(dir .. "/kosurf-wpe-power")))
end

-- The WebKit engine: the one inside this plugin's folder, or one installed
-- beside KOReader by an earlier version. KOReader gives the plugin a relative
-- path; kosurf.sh and the messages need the full one.
function Kosurf:webkitDir()
    local inside = self.path and ffiUtil.realpath(self.path .. "/webkit")
    if inside and installed(inside) then return inside end
    return Launcher.WEBKIT_DIR
end

-- Where an engine keeps its profile, log and handoff note.
function Kosurf:dataDir(dir)
    if dir == self:webkitDir() then return Launcher.WEBKIT_DIR .. "/data" end
    return dir .. "/data"
end

-- The engine to use. Chromium stays the default, so updating doesn't move
-- anyone to WebKit (a separate profile, without their sign-ins): WebKit
-- when it is chosen in the menu, or when it is the only one installed.
-- Saved pages are Chromium's: the Library opens there while it is
-- installed. An explicit folder (settings.dir) overrides all of this.
function Kosurf:dir(for_library)
    if self.settings.dir then return self.settings.dir end
    local chromium = installed(Launcher.DEFAULT_DIR)
    if for_library and chromium then return Launcher.DEFAULT_DIR end
    local webkit = self:webkitDir()
    if installed(webkit)
            and (self.settings.engine == "webkit" or not chromium) then
        return webkit
    end
    return Launcher.DEFAULT_DIR
end

local function host(url)
    return url and (url:match("^%a[%w+.-]*://([^/?#]+)") or url) or ""
end

function Kosurf:addToMainMenu(menu_items)
    menu_items.kosurf = {
        text = _("KOSurf"),
        sorting_hint = "tools",
        sub_item_table = {
            {
                text = _("Library"),
                help_text = T(_("Pages you saved to %1."), "kosurf/"),
                callback = function(menu)
                    if menu then menu:closeMenu() end
                    self:open(nil, nil, self:dir(true))
                end,
            },
            {
                text_func = function()
                    local last = self.settings.last_url
                    if last then
                        return T(_("Continue on %1"), host(last))
                    end
                    return _("Continue reading")
                end,
                enabled_func = function() return self.settings.last_url ~= nil end,
                callback = function(menu)
                    if menu then menu:closeMenu() end
                    self:open(self.settings.last_url)
                end,
            },
            {
                text = _("Open an address…"),
                keep_menu_open = true,
                callback = function(menu)
                    self:askForAddress(menu)
                end,
                separator = true,
            },
            {
                text = _("Use the WebKit engine"),
                help_text = _("Switch between WebKit and Chromium. Each engine keeps its own browsing data. Sign-in compatibility varies by site. The Library stays in Chromium, where pages are saved."),
                enabled_func = function()
                    return not self.settings.dir
                        and installed(self:webkitDir()) and installed(Launcher.DEFAULT_DIR)
                end,
                checked_func = function() return self:dir() == self:webkitDir() end,
                callback = function()
                    self.settings.engine = self:dir() == self:webkitDir() and "chromium" or "webkit"
                    self:save()
                end,
            },
            {
                text = _("Turn off Wi-Fi when KOSurf closes"),
                checked_func = function() return self.settings.wifi_off_after == true end,
                callback = function()
                    self.settings.wifi_off_after = not self.settings.wifi_off_after
                    self:save()
                end,
            },
        },
    }
end

function Kosurf:save()
    G_reader_settings:saveSetting("kosurf", self.settings)
end

function Kosurf:askForAddress(menu)
    local dialog
    dialog = InputDialog:new{
        title = _("Open an address"),
        input = "",
        input_hint = "claude.ai/public/artifacts/…",
        buttons = {{
            {
                text = _("Cancel"),
                id = "close",
                callback = function() UIManager:close(dialog) end,
            },
            {
                text = _("Open"),
                is_enter_default = true,
                callback = function()
                    local url = Launcher.address(dialog:getInputText())
                    if not url then
                        UIManager:show(InfoMessage:new{
                            text = _("Type an address, such as claude.ai/public/artifacts/…"),
                        })
                        return
                    end
                    UIManager:close(dialog)
                    if menu then menu:closeMenu() end
                    self:open(url)
                end,
            },
        }},
    }
    UIManager:show(dialog)
    dialog:onShowKeyboard()
end

-- Opens KOSurf, on `url` or on the library. Web addresses wait for Wi-Fi;
-- the library opens at once, as saved pages read without a connection.
local function sleepBlocked()
    -- Match the Kobo backend's MTK suspend guard, including full batteries.
    return Device.isMTK and Device:isMTK() and Device.powerd and Device.powerd:isCharging()
end

-- `dir` picks the engine; by default the one chosen for browsing.
function Kosurf:open(url, wake, dir)
    dir = dir or self:dir()
    if not installed(dir) then
        UIManager:show(InfoMessage:new{
            text = _("Some of KOSurf's files are missing. Copy KOSurf to the Kobo again."),
        })
        return
    end
    local function launch()
        if wake and (self.pending_wake ~= wake or Device.screen_saver_mode or sleepBlocked()) then return end
        self.pending_wake = nil
        self:run(url, dir)
    end
    if url and url:find("^https?:") then
        NetworkMgr:runWhenOnline(launch)
    else
        UIManager:nextTick(launch)
    end
end

function Kosurf:run(url, dir)
    local opening = InfoMessage:new{ text = _("Opening KOSurf…") }
    UIManager:show(opening)
    UIManager:forceRePaint()

    local indexed = pcall(function()
        require("kosurf_index")(dir, "/mnt/onboard/kosurf")
    end)
    if not indexed then logger.warn("KOSurf: keeping the last library index") end

    local released, why = Launcher.release_input(Device.input, Device)
    if released then
        for _, entry in ipairs(released) do
            logger.info("KOSurf: handing over", entry.path)
        end
    end
    if not released then
        UIManager:close(opening)
        logger.warn("KOSurf: cannot hand over input:", why)
        UIManager:show(InfoMessage:new{
            text = _("This version of KOReader can't hand the touchscreen to KOSurf."),
        })
        return
    end

    self.wake_url = nil
    self:readHandoff(dir) -- Discard a stale sleep request after an interrupted run.
    local command = Launcher.command(dir, url, Device.screen:getRotationMode(), Device,
                                     self:dataDir(dir))
    logger.info("KOSurf: opening", url and "page" or "library")
    local code = Launcher.exit_code(os.execute(command))
    local failed = Launcher.reacquire_input(Device.input, Device, released)

    -- KOReader was blocked in os.execute and missed all browsing activity.
    if UIManager.event_hook then UIManager.event_hook:execute("InputEvent") end
    UIManager:close(opening)
    UIManager:setDirty("all", "full")

    if #failed == 0 and not Launcher.usb_events_intact(Device.input) then
        table.insert(failed, "USB events")
    end
    if #failed > 0 then
        logger.err("KOSurf: could not reopen", table.concat(failed, ", "))
        UIManager:show(InfoMessage:new{
            text = _("KOReader couldn't take the touchscreen back. Restarting it."),
            timeout = 3,
        })
        UIManager:scheduleIn(3, function() UIManager:restartKOReader() end)
        return
    end

    local note = self:readHandoff(dir)
    if note.url then
        self.settings.last_url = note.url
        self:save()
    end

    if note.reason == "sleep" then
        if sleepBlocked() then
            UIManager:show(InfoMessage:new{
                text = _("KOSurf closed. Unplug the Kobo before putting it to sleep."),
                timeout = 5,
            })
            return
        end
        -- Sleep as if the power button had been pressed in KOReader, and come
        -- back to the page on waking.
        self.wake_url = note.url or false
        self.wake_dir = dir
        UIManager:suspend()
        return
    end

    if not note.reason and code == 125 then
        UIManager:show(InfoMessage:new{
            text = _("KOSurf stopped before browsing. The stock firmware security check failed. Close this message and reconnect USB to review the log."),
        })
        return
    end
    if note.reason and code == 125 then
        -- It closed normally, but a part of it wouldn't stop.
        UIManager:show(InfoMessage:new{
            text = _("KOSurf closed, but part of it is still running. If it doesn't open again, restart the Kobo."),
        })
    end
    if not note.reason and code == Launcher.SWITCH_FAILED then
        UIManager:show(InfoMessage:new{
            text = T(_("KOSurf couldn't switch to or from the artifact view and closed. Its log is in %1."),
                     self:dataDir(dir) .. "/kosurf.log"),
        })
    elseif not note.reason and code ~= 0 then
        UIManager:show(InfoMessage:new{
            text = T(_("KOSurf closed unexpectedly (%1). Its log is in %2."),
                     code, self:dataDir(dir) .. "/kosurf.log"),
        })
    end

    if self.settings.wifi_off_after and NetworkMgr:isWifiOn() then
        NetworkMgr:disableWifi()
    end
end

function Kosurf:readHandoff(dir)
    local path = self:dataDir(dir) .. "/handoff"
    local file = io.open(path, "r")
    if not file then return {} end
    local text = file:read("*a")
    file:close()
    os.remove(path)
    return Launcher.parse_handoff(text)
end

function Kosurf:onSuspend()
    self.pending_wake = nil
end

function Kosurf:onResume()
    if self.wake_url == nil then return end
    local url = self.wake_url or nil
    local dir = self.wake_dir
    self.wake_url = nil
    self.wake_dir = nil
    -- Let KOReader finish waking (and the screensaver close) first.
    local wake = {}
    self.pending_wake = wake
    UIManager:scheduleIn(1, function()
        if self.pending_wake ~= wake or Device.screen_saver_mode or sleepBlocked() then return end
        self:open(url, wake, dir)
    end)
end

return Kosurf
