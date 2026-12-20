-- SPDX-License-Identifier: GPL-3.0-or-later
-- Refresh the library before dropping privileges. Chromium can only read
-- the shared storage on stock firmware. Never serialize web history here.
local lfs = require("libs/libkoreader-lfs")
local json = require("json")

local function read(path, limit)
    local f = io.open(path, "rb")
    if not f then return "" end
    local data = f:read(limit)
    f:close()
    return data or ""
end

return function(app, folder)
    local ok, state = pcall(json.decode, read(app .. "/data/positions.json", 4194304))
    local pages = ok and type(state) == "table" and state.pages or {}
    local entries = {}
    local function scan(dir, depth)
        if depth > 16 then return end
        for name in lfs.dir(dir) do
            if name:sub(1,1) ~= "." then
                local path = dir .. "/" .. name
                local info = lfs.attributes(path)
                if info and info.mode == "directory" then
                    scan(path, depth + 1)
                elseif info and info.mode == "file" and name:lower():match("%.html?$") then
                    local url = "file://" .. path:gsub("[^%w%-%._~/]", function(c)
                        return string.format("%%%02X", c:byte())
                    end)
                    local head = read(path, 16384)
                    local title = head:match("<[Tt][Ii][Tt][Ll][Ee][^>]*>(.-)</[Tt][Ii][Tt][Ll][Ee]>") or name
                    title = title:gsub("%s+", " "):gsub("&amp;", "&")
                    local pos = pages[url]
                    entries[#entries+1] = { title=title, url=url, size=info.size,
                        modified=info.modification, progress=type(pos) == "table" and pos.progress or nil }
                end
            end
        end
    end
    scan(folder, 0)
    table.sort(entries, function(a,b) return a.modified > b.modified end)
    local path = app .. "/ui/library-data.js"
    local script = "window.KOSURF_LIBRARY = " .. (#entries == 0 and "[]" or json.encode(entries))
        .. ";\nwindow.KOSURF_LIBRARY_FOLDER = " .. json.encode(folder) .. ";\n"
    local output = assert(io.open(path .. ".tmp", "wb"))
    local written = output:write(script)
    local closed = output:close()
    assert(written and closed and os.rename(path .. ".tmp", path))
end
