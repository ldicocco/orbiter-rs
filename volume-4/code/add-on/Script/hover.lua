-- Holds a height with the hover engines.

-- ANCHOR: hover
-- The hover engines give at most this acceleration at the moment, in m/s².
function strongest(v)
  local thrust = 0
  for i = 0, v:get_groupthrustercount(THGROUP.HOVER) - 1 do
    thrust = thrust + v:get_thrustermax(v:get_groupthruster(THGROUP.HOVER, i))
  end
  return thrust / v:get_mass()
end

-- Goes to a height above the mean radius and stays there. For each meter that is missing it
-- wants an acceleration of `spring`, and for each meter per second against the motion one
-- of `damper`.
function hover(goal, spring, damper)
  local v = vessel.get_focusinterface()
  local body = v:get_gravityref()
  v:set_navmode(NAVMODE.HLEVEL)
  while true do
    local missing = goal - v:get_altitude()
    local climb = v:get_groundspeedvector(REFFRAME.HORIZON).y
    local distance = oapi.get_size(body) + v:get_altitude()
    local weight = GGRAV * oapi.get_mass(body) / distance ^ 2
    local wanted = weight + spring * missing - damper * climb
    v:set_thrustergrouplevel(THGROUP.HOVER, wanted / strongest(v))
    proc.skip()
  end
end
-- ANCHOR_END: hover

-- As a script of its own it goes 20 m up from wherever the ship is.
if not dry then
  local v = vessel.get_focusinterface()
  hover(v:get_altitude() + 20, 0.25, 1)
end
