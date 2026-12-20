-- Copyright (C) 2026 Sugata Roy
-- SPDX-License-Identifier: GPL-3.0-or-later
--
-- KOSurf in KOReader's Tools menu. KOReader hands KOSurf the screen and the
-- buttons, waits while you browse, and takes them back when KOSurf closes.
-- The power button closes KOSurf too: the Kobo then sleeps as usual and
-- KOSurf reopens on the same page when it wakes.

local Device = require("device")
local InfoMessage = require("ui/widget/infomessage")
local InputDialog = require("ui/widget/inputdialog")
local NetworkMgr = require("ui/network/manager")
local UIManager = require("ui/uimanager")
local WidgetContainer = require("ui/widget/container/widgetcontainer")
local lfs = require("libs/libkoreader-lfs")
local logger = require("logger")
local _ = require("gettext")
local T = require("ffi/util").template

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

-- Each engine's folder holds kosurf.sh and either the Chromium browser
-- (kosurf) or the WebKit engine image (engine.img).
local function installed(dir)
    return lfs.attributes(dir .. "/kosurf.sh", "mode") == "file"
        and (lfs.attributes(dir .. "/kosurf", "mode") == "file"
             or lfs.attributes(dir .. "/engine.img", "mode") == "file")
end

-- WebKit when it is installed, unless the Chromium build is chosen.
function Kosurf:dir()
    if self.settings.dir then return self.settings.dir end
    if self.settings.engine ~= "chromium" and installed(Launcher.WEBKIT_DIR) then
        return Launcher.WEBKIT_DIR
    end
    return Launcher.DEFAULT_DIR
end

function Kosurf:isInstalled()
    return installed(self:dir())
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
                    self:open(nil)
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
                help_text = _("Switch between WebKit and Chromium. Each engine keeps its own browsing data. Sign-in compatibility varies by site."),
                enabled_func = function()
                    return installed(Launcher.WEBKIT_DIR) and installed(Launcher.DEFAULT_DIR)
                end,
                checked_func = function() return self:dir() == Launcher.WEBKIT_DIR end,
                callback = function()
                    self.settings.engine = self:dir() == Launcher.WEBKIT_DIR and "chromium" or "webkit"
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

function Kosurf:open(url, wake)
    if not self:isInstalled() then
        UIManager:show(InfoMessage:new{
            text = T(_("KOSurf isn't installed. Copy it to %1 on the Kobo."), self:dir()),
        })
        return
    end
    local function launch()
        if wake and (self.pending_wake ~= wake or Device.screen_saver_mode or sleepBlocked()) then return end
        self.pending_wake = nil
        self:run(url)
    end
    if url and url:find("^https?:") then
        NetworkMgr:runWhenOnline(launch)
    else
        UIManager:nextTick(launch)
    end
end

function Kosurf:run(url)
    local opening = InfoMessage:new{ text = _("Opening KOSurf…") }
    UIManager:show(opening)
    UIManager:forceRePaint()

    local indexed = pcall(function()
        require("kosurf_index")(self:dir(), "/mnt/onboard/kosurf")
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
    self:readHandoff() -- Discard a stale sleep request after an interrupted run.
    local command = Launcher.command(self:dir(), url, Device.screen:getRotationMode(), Device)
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

    local note = self:readHandoff()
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
        UIManager:suspend()
        return
    end

    if not note.reason and code == 125 then
        UIManager:show(InfoMessage:new{
            text = _("KOSurf stopped before browsing. The stock firmware security check failed. Close this message and reconnect USB to review the log."),
        })
        return
    end
    if not note.reason and code ~= 0 then
        UIManager:show(InfoMessage:new{
            text = T(_("KOSurf closed unexpectedly (%1). Its log is in %2."),
                     code, self:dir() .. "/data/kosurf.log"),
        })
    end

    if self.settings.wifi_off_after and NetworkMgr:isWifiOn() then
        NetworkMgr:disableWifi()
    end
end

function Kosurf:readHandoff()
    local path = self:dir() .. "/data/handoff"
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
    self.wake_url = nil
    -- Let KOReader finish waking (and the screensaver close) first.
    local wake = {}
    self.pending_wake = wake
    UIManager:scheduleIn(1, function()
        if self.pending_wake ~= wake or Device.screen_saver_mode or sleepBlocked() then return end
        self:open(url, wake)
    end)
end

return Kosurf
