-- What a script finds when it begins, as far as it is written in Lua itself.
--
-- The names, and what the functions do, are those of `Script/oapi_init.lua` of the original.
-- New is everything about waiting: there a script is a thread of its own, here it is a
-- coroutine.

-- ANCHOR: numbers
PI = 3.14159265358979
PI2 = PI * 2
PI05 = 1.57079632679490
RAD = PI / 180.0          -- from degrees to radians
DEG = 180.0 / PI          -- and back
C0 = 299792458.0          -- the speed of light [m/s]
TAUA = 499.004783806      -- the time in which light travels one astronomical unit [s]
AU = C0 * TAUA            -- the astronomical unit [m]
GGRAV = 6.67259e-11       -- the constant of gravitation [m^3/(kg s^2)]
G0 = 9.81                 -- the acceleration of a falling stone on the Earth [m/s^2]
ATMP = 101.4e3            -- the pressure of the air at sea level [Pa]
ATMD = 1.293              -- its density [kg/m^3]
-- ANCHOR_END: numbers

ktable = {
  Q = 0x10, W = 0x11, E = 0x12, R = 0x13, T = 0x14, Y = 0x15, U = 0x16, I = 0x17,
  O = 0x18, P = 0x19, A = 0x1E, S = 0x1F, D = 0x20, F = 0x21, G = 0x22, H = 0x23,
  J = 0x24, K = 0x25, L = 0x26, Z = 0x2C, X = 0x2D, C = 0x2E, V = 0x2F, B = 0x30,
  N = 0x31, M = 0x32,
}

-- ANCHOR: files
-- Lua's own `dofile` is a function in C, and nobody can wait inside of one. This one is not.
function dofile(path)
  local chunk, problem = loadfile(path)
  if not chunk then
    error(problem, 2)
  end
  return chunk()
end

function run(script)
  return dofile('Script/' .. script .. '.lua')
end

function run_global(script)
  return dofile(script)
end

-- A module is a file that is run once. It is looked for among the scripts, and then beside
-- the script of a ship.
package = { loaded = {}, folders = { 'Script/' } }

local function find(name)
  local path = name:gsub('%.', '/') .. '.lua'
  for _, folder in ipairs(package.folders) do
    local chunk, problem = loadfile(folder .. path)
    if chunk then
      return chunk
    elseif not problem:find('^cannot open') then
      error(problem, 3)
    end
  end
  error('cannot find ' .. path, 3)
end

function require(name)
  local known = package.loaded[name]
  if known == nil then
    known = find(name)()
    if known == nil then
      known = true
    end
    package.loaded[name] = known
  end
  return known
end
-- ANCHOR_END: files

-- ANCHOR: skip
-- Everything that waits ends up here. The program resumes the script in the next step.
function proc.skip()
  coroutine.yield()
end

proc.Frameskip = proc.skip
-- ANCHOR_END: skip

-- ANCHOR: catch
-- In Lua 5.1 a function that is called through `pcall` cannot wait. In a coroutine it can:
-- when it pauses, whoever called `pcall` pauses, too, and goes on with it afterwards.
local resume, status = coroutine.resume, coroutine.status
local is_overdue, count_resume = proc.is_overdue, proc.count_resume
proc.count_resume = nil

-- An error, or the news that the script has worked too long without a pause. Nobody can
-- catch the second one.
local function checked(ok, ...)
  if not ok and is_overdue() then
    error((...), 0)
  end
  return ok, ...
end

function coroutine.resume(co, ...)
  count_resume()
  return checked(resume(co, ...))
end

function coroutine.wrap(func)
  local co = coroutine.create(func)
  local function result(ok, ...)
    if not ok then
      error((...), 0)
    end
    return ...
  end
  return function(...)
    return result(coroutine.resume(co, ...))
  end
end

local function go_on(co, ok, ...)
  if ok and status(co) == 'suspended' then
    return go_on(co, coroutine.resume(co, coroutine.yield(...)))
  end
  return ok, ...
end

function pcall(func, ...)
  local co = coroutine.create(function(...) return func(...) end)
  return go_on(co, coroutine.resume(co, ...))
end

function xpcall(func, handler)
  local function result(ok, ...)
    if ok then
      return ok, ...
    end
    return ok, handler(...)
  end
  return result(pcall(func))
end
-- ANCHOR_END: catch

-- ANCHOR: jobs
-- Jobs in the background. `branch[n]` is a coroutine, as in the original.
branch = { count = 0, nslot = 0 }

-- The number of this step, and that of the step in which each job has begun.
local now, begun = 0, {}

local function forget(n)
  if branch[n] ~= nil then
    branch[n] = nil
    branch.count = branch.count - 1
  end
end

local function continue_job(n, ...)
  local job = branch[n]
  local ok, problem = resume(job, ...)
  if not ok then
    term.err('job ' .. n .. ': ' .. tostring(problem))
  end
  -- A job can kill itself, and another one can have its number then.
  if status(job) == 'dead' and branch[n] == job then
    forget(n)
  end
end

function proc.bg(func, ...)
  local n = 1
  while branch[n] ~= nil do
    n = n + 1
  end
  branch.nslot = math.max(branch.nslot, n)
  branch[n], begun[n] = coroutine.create(func), now
  branch.count = branch.count + 1
  term.out('job id=' .. n .. ' (' .. branch.count .. ' jobs)')
  continue_job(n, ...)
  count_resume()
  return n
end

function proc.kill(n)
  if branch[n] ~= nil then
    forget(n)
    term.out('job ' .. n .. ' killed (' .. branch.count .. ' jobs left)')
  end
end

-- The program calls this in every step, after the script itself. If no time passes,
-- because the simulation is paused, the jobs wait. If one has worked too long, the
-- others wait for the next step.
function _idle(time_passes)
  for n = 1, time_passes and branch.nslot or 0 do
    if is_overdue() then
      break
    end
    -- One that has begun in this step has done its part already.
    if branch[n] ~= nil and begun[n] ~= now then
      continue_job(n)
    end
  end
  now = now + 1
  return branch.count
end

function _nbranch()
  return branch.count
end
-- ANCHOR_END: jobs

-- ANCHOR: waiting
-- ANCHOR: wait
local function wait_until(is_over, f, ...)
  while not is_over() do
    if f then
      f(...)
    end
    proc.skip()
  end
end

function proc.wait_simtime(t, f, ...)
  wait_until(function() return oapi.get_simtime() >= t end, f, ...)
end

function proc.wait_simdt(dt, f, ...)
  proc.wait_simtime(oapi.get_simtime() + dt, f, ...)
end
-- ANCHOR_END: wait

function proc.wait_systime(t, f, ...)
  wait_until(function() return oapi.get_systime() >= t end, f, ...)
end

function proc.wait_sysdt(dt, f, ...)
  proc.wait_systime(oapi.get_systime() + dt, f, ...)
end

function proc.wait_frames(n, f, ...)
  local left = n
  wait_until(function()
    left = left - 1
    return left < 0
  end, f, ...)
end

function proc.wait_ge(f, goal, ...)
  while f(...) < goal do proc.skip() end
end

function proc.wait_le(f, goal, ...)
  while f(...) > goal do proc.skip() end
end

function proc.wait_input(title)
  oapi.open_inputbox(title)
  local answer = oapi.receive_input()
  while answer == nil do
    proc.skip()
    answer = oapi.receive_input()
  end
  return answer
end
-- ANCHOR_END: waiting

-- ANCHOR: help
-- Two topics that the original knows, too: `help(orbiter)` and `help(api)`.
orbiter, api = 'intro.htm', 'script/ScriptRef.htm'

function help(topic)
  if topic == nil then
    term.out('A terminal for scripts in ' .. _VERSION .. '.')
    term.out('A line runs as soon as you have typed it, for example')
    term.out('  v = vessel.get_focusinterface()')
    term.out('  term.out(v:get_altitude())')
    term.out('  run(\'Demos/atlantis_ascent\')')
    term.out('help(api) says where all functions are listed.')
  elseif topic == api then
    term.out('Appendix B of Volume 4 of the book lists all functions.')
  elseif topic == orbiter then
    term.out('The User Manual is in the folder manual of this program.')
  elseif type(topic) == 'table' and topic.file then
    term.out('This text is in ' .. topic.file .. ', which only Windows can show.')
  else
    term.out('There is no text about this.')
  end
end
-- ANCHOR_END: help

-- Short ways to write a value.
function _V(x, y, z)
  return { x = x, y = y, z = z }
end

function _M(m11, m12, m13, m21, m22, m23, m31, m32, m33)
  return {
    m11 = m11, m12 = m12, m13 = m13,
    m21 = m21, m22 = m22, m23 = m23,
    m31 = m31, m32 = m32, m33 = m33,
  }
end

function _R(left, top, right, bottom)
  return { left = left, top = top, right = right, bottom = bottom }
end

function _COLOUR4(r, g, b, a)
  return { r = r, g = g, b = b, a = a }
end

function _RGB(r, g, b)
  return r + g * 256 + b * 65536
end

-- A class: call it for a new object, which its function `new` completes.
function Class(parent)
  local class = {}
  class.__index = class
  local meta = parent or {}
  setmetatable(class, meta)
  meta.__call = function(self, ...)
    local object = setmetatable({}, self)
    if object.new then
      object.new(object, ...)
    end
    return object
  end
  return class
end

-- An object that looks for its fields in `first`, and then in an object of the program.
-- A function of the program gets its own object as the first argument.
local function extend(object, first, second)
  return setmetatable(object, {
    __index = function(_, key)
      local own = first[key]
      if own ~= nil then
        return own
      end
      local thing = second()
      local value = thing[key]
      if type(value) ~= 'function' then
        return value
      end
      return function(_, ...)
        return value(thing, ...)
      end
    end,
  })
end

-- An instrument that is a table of functions.
function MFDModule(implementation)
  local module = {}
  module.__index = module
  function module.__call(_, mfd, width, height, ship, thing)
    local instrument = extend({}, implementation, function() return thing end)
    instrument:new(mfd, width, height, ship)
    return instrument
  end
  return setmetatable(module, module)
end

-- A ship that is a table of functions. `vi` is the ship as the program knows it.
function VesselClass(parent)
  parent = parent or {}
  local own = {}
  for name, value in pairs(parent) do
    if type(value) == 'function' then
      own[name] = value
    end
  end
  return extend(own, parent, function() return vi end)
end

-- The names of these functions in C++, and the ones that the program calls.
local callbacks = {
  clbkSetClassCaps = 'clbk_setclasscaps',
  clbkPostCreation = 'clbk_postcreation',
  clbkPreStep = 'clbk_prestep',
  clbkPostStep = 'clbk_poststep',
  clbkSaveState = 'clbk_savestate',
  clbkLoadStateEx = 'clbk_loadstateex',
  clbkConsumeDirectKey = 'clbk_consumedirectkey',
  clbkConsumeBufferedKey = 'clbk_consumebufferedkey',
  clbkFocusChanged = 'clbk_focuschanged',
  clbkPlaybackEvent = 'clbk_playbackevent',
  clbkRCSMode = 'clbk_RCSmode',
  clbkADCtrlMode = 'clbk_ADctrlmode',
  clbkHUDMode = 'clbk_HUDmode',
  clbkMFDMode = 'clbk_MFDmode',
  clbkNavMode = 'clbk_NAVmode',
  clbkDockEvent = 'clbk_dockevent',
  clbkAnimate = 'clbk_animate',
  clbkLoadGenericCockpit = 'clbk_loadgenericcockpit',
  clbkPanelMouseEvent = 'clbk_panelmouseevent',
  clbkPanelRedrawEvent = 'clbk_panelredrawevent',
  clbkLoadVC = 'clbk_loadVC',
  clbkVisualCreated = 'clbk_visualcreated',
  clbkVisualDestroyed = 'clbk_visualdestroyed',
  clbkVCMouseEvent = 'clbk_VCmouseevent',
  clbkVCRedrawEvent = 'clbk_VCredrawevent',
  clbkDrawHUD = 'clbk_drawHUD',
  clbkNavProcess = 'clbk_navprocess',
  clbkLoadPanel2D = 'clbk_loadpanel2d',
  clbkRenderHUD = 'clbk_renderHUD',
  clbkGetRadiationForce = 'clbk_getradiationforce',
  new = 'clbk_new',
  destroy = 'clbk_destroy',
}

-- Makes the functions of a ship global, where the program looks for them.
function register_vesselclass(ship, has_cpp_names)
  for name, value in pairs(ship) do
    if type(value) == 'function' and name:sub(1, 1) ~= '_' then
      local global = has_cpp_names and callbacks[name] or name
      if strictmode_add_global then
        strictmode_add_global(global)
      end
      _G[global] = function(...) return value(ship, ...) end
    end
  end
end

-- Parts of an animation.
function MGROUP_ROTATE(mesh, grp, ref, axis, angle)
  return oapi.create_animationcomponent {
    type = 'rotation', mesh = mesh, grp = grp, ref = ref, axis = axis, angle = angle,
  }
end

function MGROUP_TRANSLATE(mesh, grp, shift)
  return oapi.create_animationcomponent {
    type = 'translation', mesh = mesh, grp = grp, shift = shift,
  }
end

function MGROUP_SCALE(mesh, grp, ref, scale)
  return oapi.create_animationcomponent {
    type = 'scaling', mesh = mesh, grp = grp, ref = ref, scale = scale,
  }
end

-- The lines of a scenario that belong to a ship.
function scenario_lines(scenario)
  return function() return oapi.readscenario_nextline(scenario) end
end

local kinds = {
  ['%d'] = function(word)
    if not word:find('[^0-9%-]') then return tonumber(word) end
  end,
  ['%f'] = tonumber,
  ['%b'] = function(word)
    if word == '0' or word == 'false' then return false end
    if word == '1' or word == 'true' then return true end
  end,
  ['%s'] = tostring,
}

-- Compares a line with a pattern such as 'TANK %f %b'. The values are in `result.res`.
function scenario_line_match(line, format, result)
  local patterns, readers = {}, {}
  for word in format:gmatch('%S+') do
    if kinds[word] then
      table.insert(readers, kinds[word])
      word = '(%S+)'
    end
    table.insert(patterns, word)
  end
  local found = { line:match(table.concat(patterns, '%s+')) }
  if #found == 0 then
    return false
  end
  result.res = {}
  for number, read in ipairs(readers) do
    local value = read(found[number])
    if value == nil then
      return false
    end
    result.res[number] = value
  end
  return true
end

function KEYMOD_CONTROL(keys)
  return oapi.keydown(keys, OAPI_KEY.LCONTROL) or oapi.keydown(keys, OAPI_KEY.RCONTROL)
end

function KEYMOD_ALT(keys)
  return oapi.keydown(keys, OAPI_KEY.LALT) or oapi.keydown(keys, OAPI_KEY.RALT)
end

function KEYMOD_SHIFT(keys)
  return oapi.keydown(keys, OAPI_KEY.LSHIFT) or oapi.keydown(keys, OAPI_KEY.RSHIFT)
end

function simplecopy(thing)
  if type(thing) ~= 'table' then
    return thing
  end
  local copy = {}
  for key, value in pairs(thing) do
    copy[key] = simplecopy(value)
  end
  return copy
end
