-- A ship that writes down everything that happens to it, for `ships.rs`.

local pages = require 'pages'
local count, room, is_torn = 0, 0, false

local function note(...)
    table.insert(pages.book, table.concat({...}, ' '))
end

function read()
    return table.concat(pages.book, ', ')
end

function tear()
    is_torn = true
    pages.book = {}
end

function clbk_setclasscaps(cfg)
    local crew = oapi.readitem_int(cfg, 'Crew')
    note('caps', crew)
    vi:set_emptymass(1000 + 100 * crew)
    vi:set_size(5)
end

function clbk_loadstateex(scn, status)
    for line in scenario_lines(scn) do
        local found = {}
        if scenario_line_match(line, 'PAGES %d of %d', found) then
            count, room = found.res[1], found.res[2]
        end
    end
    note('load', count)
end

function clbk_savestate(scn)
    oapi.writescenario_string(scn, 'PAGES', count .. ' of ' .. room)
    oapi.writescenario_float(scn, 'TIME', oapi.get_simtime())
    vi:set_emptymass(5)
end

function clbk_postcreation()
    note('created')
end

function clbk_focuschanged(has_focus, new, old)
    note('focus', tostring(has_focus))
end

function clbk_RCSmode(mode)
    note('rcs', mode)
end

function clbk_prestep(t, dt, mjd)
    if is_torn then
        error('there is no page')
    end
    count = count + 1
    note(string.format('step %.1f', t))
end

function clbk_consumebufferedkey(key, is_down, held)
    if key == OAPI_KEY.G then
        note('key G', tostring(is_down))
        return true
    end
    return false
end

function clbk_consumedirectkey(held)
    if oapi.keydown(held, OAPI_KEY.K) then
        oapi.resetkey(held, OAPI_KEY.K)
    end
end
