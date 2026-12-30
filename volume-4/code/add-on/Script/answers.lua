-- Answers to the exercises of Chapter 11.

dry = true
run('hover')

-- ANCHOR: careful
-- Slows the time down before a damper of this strength looks too seldom.
function be_careful(damper)
  if damper * oapi.get_simstep() > 1 and oapi.get_tacc() > 10 then
    oapi.set_tacc(10)
  end
end

-- Holds a height with any time warp.
function hover_with_care(goal, spring, damper)
  proc.bg(hover, goal, spring, damper)
  while true do
    be_careful(damper)
    proc.skip()
  end
end
-- ANCHOR_END: careful

-- ANCHOR: far
local function limit(value, most)
  return math.max(-most, math.min(most, value))
end

-- Goes to a height, but never faster than `fastest`.
function go(goal, fastest, damper)
  local v = vessel.get_focusinterface()
  local body = v:get_gravityref()
  v:set_navmode(NAVMODE.HLEVEL)
  while true do
    local missing = goal - v:get_altitude()
    local climb = v:get_groundspeedvector(REFFRAME.HORIZON).y
    local distance = oapi.get_size(body) + v:get_altitude()
    local weight = GGRAV * oapi.get_mass(body) / distance ^ 2
    -- Without this limit it is a spring with critical damping. With it, the ship brakes
    -- with half of its weight, and on the way up it has nothing else.
    local slope = math.min(damper / 4, 0.5 * weight / fastest)
    local wanted = weight + damper * (limit(slope * missing, fastest) - climb)
    v:set_thrustergrouplevel(THGROUP.HOVER, wanted / strongest(v))
    proc.skip()
  end
end
-- ANCHOR_END: far

-- ANCHOR: pair
-- Lets one Quadcopter lead, and the other one fly beside it, `gap` meters to the right.
function fly_beside(leader, follower, course, speed, gap)
  local one = vessel.get_interface(leader)
  local other = vessel.get_interface(follower)
  one:set_alt(20)
  other:set_alt(20)
  one:set_course(course, speed)
  one:set_autoheading(true)
  local east, north = math.sin(course * RAD), math.cos(course * RAD)
  while true do
    local here, there = one:get_equpos(), other:get_equpos()
    -- From where the other one is to where it should be, in meters.
    local right = (here.lng - there.lng) * math.cos(here.lat) * here.rad + gap * north
    local up = (here.lat - there.lat) * here.rad - gap * east
    -- The speed of the leader, and more if something is missing.
    local x = speed * east + 0.3 * right
    local z = speed * north + 0.3 * up
    other:set_course(math.atan2(x, z) * DEG, math.min(math.sqrt(x * x + z * z), 10))
    proc.skip()
  end
end
-- ANCHOR_END: pair
