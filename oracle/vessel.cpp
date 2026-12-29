// Golden-vector generator for the autopilots of a ship.
//
// Vessel.cpp needs the whole program, so the Makefile cuts two pieces out of it, unchanged:
// the part of Vessel::UpdateThrustForces that deals with the navigation modes, and
// Vessel::HoverHoldAltitude. The class below is what they need to run.
//
// The ship points along the axes of the world. Its thrusters are equally strong in both
// directions of an axis, and no thruster belongs to two groups, which hides two peculiarities
// of the original (Volume 2, Chapter 8).

#include <stdio.h>
#include <stdint.h>
#include <math.h>
#include <algorithm>
#include "Vecmat.h"

using std::max;
using std::min;

#ifndef RAD
#define RAD (3.14159265358979323846 / 180.0)
#endif

// OrbiterAPI.h
enum { THGROUP_MAIN, THGROUP_RETRO, THGROUP_HOVER, THGROUP_ATT_PITCHUP, THGROUP_ATT_PITCHDOWN,
       THGROUP_ATT_YAWLEFT, THGROUP_ATT_YAWRIGHT, THGROUP_ATT_BANKLEFT, THGROUP_ATT_BANKRIGHT,
       GROUPS };
enum { NAVMODE_KILLROT = 1 };
enum { NAVBIT_KILLROT = 1, NAVBIT_HLEVEL = 2, NAVBIT_PROGRADE = 4, NAVBIT_RETROGRADE = 8,
       NAVBIT_NORMAL = 16, NAVBIT_ANTINORMAL = 32, NAVBIT_HOLDALT = 64 };

struct { double iSimDT, SimT1; } td;

// A module that leaves the modes to the program.
struct VESSEL4 {
    int Version() const { return 0; }
    int clbkNavProcess(int mode) { return mode; }
};

struct State {
    Vector angvel;
    const Vector &AngVel() const { return angvel; }
};

struct Planet {
    Vector GVel() const { return Vector(); }
    Vector GPos() const { return Vector(); }
};

struct Composite {
    void GetPMI(const void *, Vector &) const {}
};

struct Vessel {
    int navmode = 0;
    struct { VESSEL4 *v; } modIntf;
    Composite *supervessel = nullptr;
    Planet body, *cbody = &body;
    State state;
    Vector pmi, pos, vel;
    double mass = 1.0, max_angular_moment[6];
    struct { double pitch, bank, alt, alt0, vspd; } sp;
    struct { double alt, palt, valt, T; bool terrain; } hoverhold;
    double level[GROUPS], hover_thrust = 0.0;

    const State *S0() const { return &state; }
    Vector GPos() const { return pos; }
    Vector GVel() const { return vel; }
    Matrix GRot() const { return Matrix(1, 0, 0, 0, 1, 0, 0, 0, 1); }
    double MaxAngularMoment(int i) const { return max_angular_moment[i]; }
    double GetThrusterGroupMaxth(int) const { return hover_thrust; }
    void IncThrusterGroupOverride(int group, double x) { level[group] += x; }
    void SetThrusterGroupOverride(int group, double x) { level[group] = x; }
    void IncThrusterGroupLevel(int group, double x) { level[group] += x; }
    void ClrNavMode(int) {}

    void HoverHoldAltitude();
    void Autopilots()
    {
        std::fill(level, level + GROUPS, 0.0);
#include "Autopilots.inc"
    }
};
#include "HoverHoldAltitude.inc"

// ---------------------------------------------------------------- PRNG, as in dynamics.cpp

static uint64_t rngstate = 0xA070B1107ull;

static double rnd()
{
    rngstate ^= rngstate >> 12;
    rngstate ^= rngstate << 25;
    rngstate ^= rngstate >> 27;
    uint64_t r = rngstate * 0x2545F4914F6CDD1Dull;
    return (double)(r >> 11) * (1.0 / 9007199254740992.0);
}

static double rndr(double lo, double hi) { return lo + (hi - lo) * rnd(); }

static Vector rndvec(double scale)
{
    double x = rndr(-scale, scale), y = rndr(-scale, scale), z = rndr(-scale, scale);
    return Vector(x, y, z);
}

// ---------------------------------------------------------------- JSON out

static void pd(const char *k, double x) { printf(",\"%s\":%.17g", k, x); }
static void pvec(const char *k, const Vector &v)
{
    printf(",\"%s\":[%.17g,%.17g,%.17g]", k, v.x, v.y, v.z);
}

// The levels as one number for each axis: nose up, nose left, right wing down.
static void plevels(const Vessel &v)
{
    pvec("levels", Vector(v.level[THGROUP_ATT_PITCHUP] - v.level[THGROUP_ATT_PITCHDOWN],
                          v.level[THGROUP_ATT_YAWLEFT] - v.level[THGROUP_ATT_YAWRIGHT],
                          v.level[THGROUP_ATT_BANKRIGHT] - v.level[THGROUP_ATT_BANKLEFT]));
}

static VESSEL4 module;

// A ship with random numbers, that turns at up to `spin` degrees per second.
static Vessel ship(double spin)
{
    Vessel v;
    v.modIntf.v = &module;
    v.mass = pow(10.0, rndr(3.0, 5.5));
    v.pmi = Vector(rndr(1, 100), rndr(1, 100), rndr(1, 60));
    v.state.angvel = rndvec(spin * RAD);
    for (int axis = 0; axis < 3; axis++) {
        // Strong enough for 1 to 30 degrees per second in a second.
        double inertia = (axis == 0 ? v.pmi.x : axis == 1 ? v.pmi.y : v.pmi.z) * v.mass;
        v.max_angular_moment[2 * axis] = v.max_angular_moment[2 * axis + 1] =
            inertia * rndr(1, 30) * RAD;
    }
    double step = rnd() < 0.7 ? rndr(0.01, 0.1) : rndr(0.1, 1.5);
    td.iSimDT = 1.0 / step;
    return v;
}

static void pship(const Vessel &v, const char *separator)
{
    printf("%s{\"mass\":%.17g", separator, v.mass);
    pvec("inertia", v.pmi);
    pvec("spin", v.state.angvel);
    pvec("torque", Vector(v.max_angular_moment[0], v.max_angular_moment[2],
                          v.max_angular_moment[4]));
    pd("step", 1.0 / td.iSimDT);
}

int main()
{
    printf("{\n\"stop\":[\n");
    for (int i = 0; i < 60; i++) {
        Vessel v = ship(i % 2 ? 60.0 : 0.5);
        v.navmode = NAVBIT_KILLROT;
        v.Autopilots();
        pship(v, i ? ",\n" : "");
        plevels(v);
        printf("}");
    }

    printf("],\n\"toward\":[\n");
    for (int i = 0; i < 80; i++) {
        Vessel v = ship(8.0);
        v.navmode = NAVBIT_PROGRADE << (i % 4);
        v.pos = rndvec(1e7);
        v.vel = rndvec(8e3);
        if (i % 8 >= 4) {
            // Nearly there: the ship points along z, and this is its direction.
            Vector goal(rndr(-0.1, 0.1), rndr(-0.1, 0.1), 1.0), side = rndvec(1.0);
            bool along = i % 4 < 2;
            double sign = i % 2 ? -1.0 : 1.0;
            if (along) v.vel = goal * (sign * 7e3);
            else {
                // The normal is v x r.
                v.vel = crossp(goal, side) * 7e3;
                v.pos = crossp(goal, v.vel) * (sign * 1e3);
            }
        }
        v.Autopilots();
        pship(v, i ? ",\n" : "");
        printf(",\"direction\":%d", i % 4);
        pvec("position", v.pos);
        pvec("velocity", v.vel);
        plevels(v);
        printf("}");
    }

    printf("],\n\"level\":[\n");
    for (int i = 0; i < 40; i++) {
        Vessel v = ship(5.0);
        v.navmode = NAVBIT_HLEVEL;
        v.sp.pitch = rndr(-80, 80) * RAD;
        v.sp.bank = rndr(-180, 180) * RAD;
        v.Autopilots();
        pship(v, i ? ",\n" : "");
        pd("pitch", v.sp.pitch);
        pd("bank", v.sp.bank);
        plevels(v);
        printf("}");
    }

    printf("],\n\"hover\":[\n");
    for (int i = 0; i < 40; i++) {
        Vessel v = ship(0.0);
        double step = 1.0 / td.iSimDT;
        v.navmode = NAVBIT_HOLDALT;
        v.hover_thrust = v.mass * rndr(2, 20);
        v.hoverhold.terrain = false;
        v.hoverhold.alt = rndr(10, 1000);
        v.hoverhold.valt = rndr(-5, 5);
        v.hoverhold.T = 0.0;
        td.SimT1 = step;
        v.sp.alt0 = v.hoverhold.alt + (i % 2 ? rndr(-20, 20) : rndr(-500, 500));
        v.sp.vspd = v.hoverhold.valt + rndr(-2, 2) * step;
        double before = v.hoverhold.valt;
        v.Autopilots();
        printf("%s{\"step\":%.17g", i ? ",\n" : "", step);
        pd("wanted", v.hoverhold.alt);
        pd("altitude", v.sp.alt0);
        pd("before", before);
        pd("climb", v.sp.vspd);
        pd("strongest", v.hover_thrust / v.mass);
        pd("change", v.level[THGROUP_HOVER]);
        printf("}");
    }
    printf("]\n}\n");
}
