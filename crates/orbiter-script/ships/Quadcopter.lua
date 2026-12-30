-- A small helicopter with four rotors and no other engine.
--
-- Port of: Src/Vessel/Quadcopter/Quadcopter.cpp,
--   Src/Vessel/Quadcopter/PropulsionSubsys.cpp, Src/Vessel/Quadcopter/QuadcopterLua.cpp
--
-- In the original this ship is a program in C++. Here it is a script, as an example of
-- a ship that steers itself. All distances are in meters, all angles in radians.

-- ANCHOR: rotors
-- The rotors, and the way in which each of them turns: 1 is to the left.
local ROTORS = {
    {pos = _V(-0.4, 0.15,  0.4), spin =  1}, -- in front, left
    {pos = _V( 0.4, 0.15,  0.4), spin = -1}, -- in front, right
    {pos = _V(-0.4, 0.15, -0.4), spin = -1}, -- behind, left
    {pos = _V( 0.4, 0.15, -0.4), spin =  1}, -- behind, right
}
local UP = _V(0, 1, 0)

-- The force of a rotor, in newtons. The air pushes it up, and holds it back while it
-- turns: this turns the ship the other way.
local function force_of(rotor, throttle, density)
    local lift = vec.mul(UP, 8.0 * density * throttle)
    local back = vec.crossp(UP, vec.unit(rotor.pos))
    return vec.add(lift, vec.mul(back, 0.5 * throttle * rotor.spin))
end
-- ANCHOR_END: rotors

-- ANCHOR: state
-- What the ship holds, if somebody has asked for it, and what it remembers.
local hold = {}
local direct = false
local throttle = 0
local last = {t = 0, climb = 0, right = 0, ahead = 0}
-- ANCHOR_END: state

-- ANCHOR: body
function clbk_setclasscaps(cfg)
    vi:set_size(0.3)
    vi:set_emptymass(2.0)
    vi:set_pmi(_V(0.02, 0.05, 0.02))
    vi:set_crosssections(_V(0.1, 0.6, 0.1))
    vi:set_cw({x = 1, y = 1, z = 1, zn = 1})

    -- An engine that pushes nothing. Its lever is what the pilot moves, and its tank is
    -- the battery.
    local battery = vi:create_propellantresource(0.01, 0.01)
    local engine = vi:create_thruster{
        pos = _V(0, 0, 0), dir = UP, maxth0 = 1e-10, isp0 = 1e-5, hprop = battery
    }
    vi:create_thrustergroup({engine}, THGROUP.MAIN)

    -- Four feet, and the ends of the arms.
    local points = {}
    for _, p in ipairs{
        {-0.3, -0.26,  0.3}, {-0.3, -0.26, -0.3}, {0.3, -0.26, -0.3}, {0.3, -0.26, 0.3},
        {0.6, 0.15,  0.4}, {0.6, 0.15, -0.4}, {-0.6, 0.15,  0.4}, {-0.6, 0.15, -0.4},
        {0.4, 0.15,  0.6}, {-0.4, 0.15,  0.6}, {0.4, 0.15, -0.6}, {-0.4, 0.15, -0.6},
    } do
        table.insert(points, {
            pos = _V(p[1], p[2], p[3]),
            stiffness = 1e3, damping = 5e1, mu = 1.6, mu_lng = 1.6,
        })
    end
    vi:set_touchdownpoints(points)
    vi:add_mesh('Quadcopter/quadcopter')
end
-- ANCHOR_END: body

local function limit(value, most)
    return math.max(-most, math.min(most, value))
end

-- ANCHOR: climb
-- Moves the throttle so that the ship climbs at a speed.
local function hold_climb(speed, climb, since, density)
    local acceleration = (climb - last.climb) / since
    local wanted = speed - climb
    local strongest = 6.0 * 4 * density / vi:get_mass()
    local change = limit((wanted - acceleration) / strongest, since)
    throttle = math.max(0, math.min(1, throttle + change))
end

-- The speed at which it has to climb: what the pilot wants, or what leads to a height.
local function wanted_climb()
    if hold.climb then
        return hold.climb
    elseif hold.altitude then
        return limit(0.3 * (hold.altitude - vi:get_altitude(ALTMODE.GROUND)), 5)
    end
    return 10 * (vi:get_thrustergrouplevel(THGROUP.MAIN) - 0.5)
end
-- ANCHOR_END: climb

-- ANCHOR: tilt
-- How far the ship has to lean so that it flies at a speed on a course.
local function lean_for(course, speed, right, ahead, since)
    local heading = vi:get_yaw()
    local function turn(gap, before, now, angle)
        local change = (gap - now) - (now - before) / since
        return limit(angle + limit(-0.1 * change, since), PI / 4)
    end
    local wanted_ahead = speed * math.cos(course - heading)
    local wanted_right = speed * math.sin(course - heading)
    return turn(wanted_ahead, last.ahead, ahead, vi:get_pitch()),
        turn(wanted_right, last.right, right, vi:get_bank())
end

-- How much the pilot wants, from -1 to 1.
local function stick(up, down)
    return vi:get_manualcontrollevel(up, MANCTRL.ROTMODE)
        - vi:get_manualcontrollevel(down, MANCTRL.ROTMODE)
end

-- How much more the rotors on one side have to do.
local function balance(angle, wanted, turning)
    return limit(-0.2 * (angle - wanted) - 0.1 * turning, 0.2)
end
-- ANCHOR_END: tilt

-- ANCHOR: heading
-- The same for the nose, until the ship points to where it shall.
local function turn_to(heading, turning)
    local gap = vi:get_yaw() - heading
    gap = math.atan2(math.sin(gap), math.cos(gap))
    local has_arrived = math.abs(gap) < 0.002 and math.abs(turning) < 0.001
    return limit(0.2 * gap - 0.25 * turning, 0.1), has_arrived
end
-- ANCHOR_END: heading

-- ANCHOR: fly
function clbk_prestep(t, dt, mjd)
    local density = vi:get_atmdensity()
    local since = t - last.t
    if density <= 0 or since <= 0 then
        last.t = t
        return
    end
    -- The wind in the direction of the horizon: x is east, y up, and z north.
    local v = vi:get_airspeedvector(REFFRAME.HORIZON)
    local yaw = vi:get_yaw()
    local right = v.x * math.cos(yaw) - v.z * math.sin(yaw)
    local ahead = v.x * math.sin(yaw) + v.z * math.cos(yaw)

    if direct and not (hold.climb or hold.altitude) then
        throttle = vi:get_thrustergrouplevel(THGROUP.MAIN)
    else
        hold_climb(wanted_climb(), v.y, since, density)
    end

    local pitch = stick(THGROUP.ATT_PITCHUP, THGROUP.ATT_PITCHDOWN)
    local bank = stick(THGROUP.ATT_BANKLEFT, THGROUP.ATT_BANKRIGHT)
    local nose = stick(THGROUP.ATT_YAWLEFT, THGROUP.ATT_YAWRIGHT)
    if direct then
        pitch, bank, nose = 0.01 * pitch, 0.01 * bank, 0.01 * nose
    else
        pitch, bank = pitch * PI / 4, bank * PI / 4
        if hold.course then
            pitch, bank = lean_for(hold.course, hold.speed or 0, right, ahead, since)
        end
        local turning = vi:get_angvel()
        pitch = balance(vi:get_pitch(), pitch, turning.x)
        bank = balance(vi:get_bank(), bank, -turning.z)
        if hold.follows and vec.length(v) > 5 then
            nose = turn_to(math.atan2(v.x, v.z), turning.y)
        elseif hold.heading then
            local has_arrived
            nose, has_arrived = turn_to(hold.heading, turning.y)
            if has_arrived then
                hold.heading = nil
            end
        else
            nose = limit(-0.2 * (turning.y - nose), 0.2)
        end
    end
    last = {t = t, climb = v.y, right = right, ahead = ahead}

    if throttle > 0 then
        local shares = {
            throttle + pitch - bank - nose,
            throttle + pitch + bank + nose,
            throttle - pitch - bank + nose,
            throttle - pitch + bank - nose,
        }
        for i, rotor in ipairs(ROTORS) do
            vi:add_force(force_of(rotor, shares[i], density), rotor.pos)
        end
    end
end
-- ANCHOR_END: fly

-- ANCHOR: words
-- What other scripts can say to this ship: `v:set_alt(50)`. Angles are in degrees, and
-- nothing, or nil, gives the control back to the pilot.
function set_alt(altitude)
    hold.altitude, hold.climb = altitude, nil
end

function set_vspd(speed)
    hold.climb, hold.altitude = speed, nil
end

function set_course(course, speed)
    hold.course = course and course * RAD
    hold.speed = speed or hold.speed
end

function set_hspd(speed)
    hold.speed = speed
end

function set_heading(heading)
    hold.heading, hold.follows = heading and heading * RAD, false
end

function set_autoheading(follows)
    hold.follows = follows and follows ~= 0
end

function set_directmode(is_direct)
    direct = is_direct and is_direct ~= 0
end
-- ANCHOR_END: words
