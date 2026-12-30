// Golden-vector generator for the Space Shuttle: how its wings answer to the air, the thrust
// of its engines during the ascent, its autopilot, and the angles of its engines.
//
// The Makefile cuts the functions out of the modules, unchanged. The classes below are what
// these need to run: a ship at a place above a planet, with given numbers.

#include <stdio.h>
#include <math.h>
#include <algorithm>

using std::max;
using std::min;

#define DLLEXPORT
#define PI 3.14159265358979323846
#define Pi PI
#define PI05 1.57079632679489661923
#define PI2 6.28318530717958647693
#define RAD (PI / 180.0)

typedef unsigned long DWORD;
typedef void *OBJHANDLE;
typedef union { double data[3]; struct { double x, y, z; }; } VECTOR3;
typedef union {
    double data[9];
    struct { double m11, m12, m13, m21, m22, m23, m31, m32, m33; };
} MATRIX3;
#include "Vectors.inc"

// ---------------------------------------------------------------- a ship and a planet

static double now, step_length, radius, mass, period;
static MATRIX3 turned; // the axes of the planet

static double oapiGetSimTime() { return now; }
static double oapiGetSimStep() { return step_length; }
static double oapiGetSize(OBJHANDLE) { return radius; }
static double oapiGetMass(OBJHANDLE) { return mass; }
static double oapiGetPlanetPeriod(OBJHANDLE) { return period; }
static void oapiGetRotationMatrix(OBJHANDLE, MATRIX3 *axes) { *axes = turned; }
static void oapiGlobalToLocal(OBJHANDLE, const VECTOR3 *there, VECTOR3 *here)
{
    *here = tmul(turned, *there);
}
static void oapiLocalToEqu(OBJHANDLE, const VECTOR3 &p, double *lng, double *lat, double *rad)
{
    *rad = length(p), *lng = atan2(p.z, p.x), *lat = asin(p.y / *rad);
}

enum { THGROUP_MAIN, THGROUP_ATT_PITCHUP, THGROUP_ATT_PITCHDOWN, THGROUP_ATT_YAWLEFT,
       THGROUP_ATT_YAWRIGHT, THGROUP_ATT_BANKLEFT, THGROUP_ATT_BANKRIGHT };
typedef int THRUSTER_HANDLE;

struct Atlantis_SRB {
    VECTOR3 direction;
    void SetThrustGimbal(const VECTOR3 &d) { direction = d; }
    static double ThrustProfile(double met);
};
struct Atlantis_Tank {
    Atlantis_SRB *pSRB[2];
    void SetSRBGimbal(const VECTOR3 &angle) const;
};

struct Atlantis {
    int status;
    VECTOR3 position, spin, change;
    MATRIX3 axes;    // of the ship
    MATRIX3 horizon; // east, up, north
    double ground_speed, levels[7];

    Atlantis_Tank *pET;
    VECTOR3 gimbal_pos, main_engines[3];
    THRUSTER_HANDLE th_main[3];

    void GetGlobalPos(VECTOR3 &p) const { p = position; }
    void GetRotationMatrix(MATRIX3 &r) const { r = axes; }
    void HorizonRot(const VECTOR3 &d, VECTOR3 &h) const { h = tmul(horizon, mul(axes, d)); }
    void HorizonInvRot(const VECTOR3 &h, VECTOR3 &d) const { d = tmul(axes, mul(horizon, h)); }
    void GetAngularVel(VECTOR3 &v) const { v = spin; }
    void GetAngularAcc(VECTOR3 &a) const { a = change; }
    OBJHANDLE GetGravityRef() const { return 0; }
    double GetGroundspeed() const { return ground_speed; }
    double GetThrusterGroupLevel(int group) const { return levels[group]; }
    void SetThrusterGroupLevel(int group, double level) { levels[group] = level; }
    void SetThrusterDir(int engine, const VECTOR3 &d) { main_engines[engine] = d; }
    void SetSSMEPosition(double) {}
    void GetEquPos(double &lng, double &lat, double &rad) const
    {
        VECTOR3 p = tmul(turned, position);
        oapiLocalToEqu(0, p, &lng, &lat, &rad);
    }
    double GetBank() const // as in Vesselbase.cpp
    {
        VECTOR3 up;
        HorizonInvRot(_V(0, 1, 0), up);
        return atan2(up.x, up.y);
    }

    static void VLiftCoeff(double aoa, double M, double Re, double *cl, double *cm, double *cd);
    static void HLiftCoeff(double beta, double M, double Re, double *cl, double *cm, double *cd);
    void SetSSMEGimbal(const VECTOR3 &angle);
    void AutoGimbal(const VECTOR3 &tgt_rate);
    void AutoRCS(const VECTOR3 &tgt_rate);
};

struct AscentAP {
    struct ProfSample { double t, v; };
    Atlantis *vessel;
    ProfSample *pitch_profile;
    int n_pitch_profile;
    double launch_azimuth, tgt_alt, t_roll_upright, launch_lng, launch_lat, met;
    bool active;
    double pt, pspd, acc, pacc, dacc_dt;
    bool pacc_valid;
    struct { double inc, lan, az, pitch; MATRIX3 R; } tgt;

    void SetDefaultProfiles();
    double SSMEThrustProfile(double met);
    void SetLaunchAzimuth(double azimuth);
    double CalcTargetAzimuth() const;
    double CalcTargetPitch() const;
    double GetTargetInclination();
    void GetTargetDirection(double met, VECTOR3 &dir, double &tgt_hdg) const;
    void GetTargetRate(double met, VECTOR3 &rate) const;
    double GetTargetPitchRate(double dpitch, double vpitch) const;
    double GetTargetYawRate(double dyaw, double vyaw) const;
    double GetTargetRollRate(double tgt, bool tgt_is_heading) const;
};
typedef AscentAP::ProfSample ProfSample;

#include "Drag.inc"
#include "Shuttle.inc"

// ---------------------------------------------------------------- the cases

// Numbers that look like chance and are the same everywhere.
static unsigned long long seed = 1;
static double chance(double from, double to)
{
    seed = seed * 6364136223846793005ULL + 1442695040888963407ULL;
    return from + (to - from) * (double)(seed >> 33) / 2147483648.0;
}
static VECTOR3 chances(double most)
{
    double x = chance(-most, most), y = chance(-most, most), z = chance(-most, most);
    return _V(x, y, z);
}
static MATRIX3 product(const MATRIX3 &a, const MATRIX3 &b) { return mul(a, b); }
static MATRIX3 turn(int axis, double angle)
{
    double c = cos(angle), s = sin(angle);
    if (axis == 0) return _M(1, 0, 0, 0, c, -s, 0, s, c);
    if (axis == 1) return _M(c, 0, s, 0, 1, 0, -s, 0, c);
    return _M(c, -s, 0, s, c, 0, 0, 0, 1);
}
static void print(const char *name, const VECTOR3 &v)
{
    printf("\"%s\": [%.17g, %.17g, %.17g]", name, v.x, v.y, v.z);
}
static void print(const char *name, const MATRIX3 &m)
{
    printf("\"%s\": [", name);
    for (int i = 0; i < 9; i++) printf("%s%.17g", i ? ", " : "", m.data[i]);
    printf("]");
}

static void place(Atlantis &ship, double lng, double lat)
{
    VECTOR3 up = _V(cos(lat) * cos(lng), sin(lat), cos(lat) * sin(lng));
    VECTOR3 east = _V(-sin(lng), 0, cos(lng)), north = crossp(east, up);
    ship.position = mul(turned, up * (radius + 1e5));
    ship.horizon = product(turned, _M(east.x, up.x, north.x, east.y, up.y, north.y, east.z,
                                      up.z, north.z));
}

static void wings()
{
    printf("\"wings\": [");
    for (int degrees = -180; degrees <= 180; degrees += 7) {
        double a[3], b[3];
        Atlantis::VLiftCoeff(degrees * RAD, 0.5, 0, a, a + 1, a + 2);
        Atlantis::HLiftCoeff(degrees * RAD, 0.5, 0, b, b + 1, b + 2);
        printf("%s\n{\"angle\": %d, \"wing\": [%.17g, %.17g, %.17g], \"fin\": [%.17g, %.17g, "
               "%.17g]}", degrees > -180 ? "," : "", degrees, a[0], a[1], a[2], b[0], b[1], b[2]);
    }
    printf("\n]");
}

static void levels()
{
    Atlantis ship = {1};
    AscentAP pilot = {&ship};
    printf("\"levels\": [");
    for (int i = 0; i <= 80; i++) {
        double met = -5 + 2.5 * i;
        ship.status = met < 0 ? 0 : 1;
        printf("%s\n[%.17g, %.17g, %.17g]", i ? "," : "", met, Atlantis_SRB::ThrustProfile(met),
               pilot.SSMEThrustProfile(met));
    }
    printf("\n]");
}

// The last two minutes with a tank that becomes empty: thrust over mass, without gravity.
static void limiter()
{
    Atlantis ship = {2};
    AscentAP pilot = {&ship};
    pilot.pt = -1;
    double kilograms = 330e3;
    ship.levels[THGROUP_MAIN] = 1;
    ship.ground_speed = 5000;
    printf("\"limiter\": [");
    for (int i = 0; i < 400; i++) {
        double dt = i % 3 ? 0.25 : 0.4;
        now = i ? now + dt : 400;
        double lever = ship.levels[THGROUP_MAIN];
        ship.ground_speed += 6.5e6 * lever / kilograms * dt;
        kilograms -= 1465 * lever * dt;
        double level = pilot.SSMEThrustProfile(now);
        if (level >= 0) ship.levels[THGROUP_MAIN] = level;
        printf("%s\n[%.17g, %.17g, %.17g]", i ? "," : "", dt, ship.ground_speed,
               ship.levels[THGROUP_MAIN]);
    }
    printf("\n]");
}

static void aims()
{
    printf("\"aims\": [");
    for (int i = 0; i < 300; i++) {
        Atlantis ship = {1};
        AscentAP pilot = {&ship};
        pilot.SetDefaultProfiles();
        pilot.active = true;
        turned = product(turn(0, chance(-3, 3)), turn(1, chance(-3, 3)));
        double lng = chance(-PI, PI), lat = chance(-1, 1), azimuth = chance(0, PI2);
        place(ship, lng, lat);
        pilot.SetLaunchAzimuth(azimuth);
        double here[2] = {lng + chance(-0.4, 0.4), lat + chance(-0.3, 0.3)};
        place(ship, here[0], here[1]);
        // In every tenth case the tank has gone.
        ship.status = i % 10 ? 1 + i % 2 : 3;
        pilot.met = i % 5 ? chance(0, 600) : chance(0, 40);
        MATRIX3 attitude = product(product(turn(1, chance(-3, 3)), turn(0, chance(-1.4, 1.4))),
                                   turn(2, chance(-3, 3)));
        ship.axes = product(ship.horizon, attitude);
        ship.spin = chances(0.1);
        pilot.tgt.az = pilot.CalcTargetAzimuth();
        pilot.tgt.pitch = pilot.CalcTargetPitch();
        VECTOR3 rate;
        pilot.GetTargetRate(pilot.met, rate);
        printf("%s\n{\"launch\": [%.17g, %.17g, %.17g], \"here\": [%.17g, %.17g], \"time\": %.17g, "
               "\"tank\": %d, ", i ? "," : "", lng, lat, azimuth, here[0], here[1], pilot.met,
               ship.status < 3);
        print("attitude", attitude), printf(", "), print("spin", ship.spin);
        printf(", \"aim\": [%.17g, %.17g], ", pilot.tgt.az, pilot.tgt.pitch);
        print("rate", rate), printf("}");
    }
    printf("\n]");
}

static void inclinations()
{
    printf("\"inclinations\": [");
    for (int i = 0; i < 40; i++) {
        Atlantis ship = {0};
        AscentAP pilot = {&ship};
        pilot.launch_lat = chance(-1.4, 1.4), pilot.launch_azimuth = chance(0, PI2);
        pilot.tgt_alt = chance(1e5, 1e6);
        printf("%s\n{\"in\": [%.17g, %.17g, %.17g], \"out\": %.17g}", i ? "," : "",
               pilot.launch_lat, pilot.launch_azimuth, pilot.tgt_alt,
               pilot.GetTargetInclination());
    }
    printf("\n], \"planet\": [%.17g, %.17g, %.17g]", mass * GGRAV, radius, period);
}

// Engines that follow a ship which swings, first with boosters and then without.
static void gimbals()
{
    step_length = 1 / 60.0;
    Atlantis_SRB left = {}, right = {};
    Atlantis_Tank tank = {{&left, &right}};
    Atlantis ship = {1};
    ship.pET = &tank;
    for (int i = 0; i < 3; i++) ship.th_main[i] = i;
    ship.gimbal_pos = _V(-2.3 * RAD, 0, 0);
    printf("\"gimbals\": [");
    for (int i = 0; i < 200; i++) {
        ship.status = i < 100 ? 1 : 2;
        ship.spin = chances(0.05), ship.change = chances(0.02);
        VECTOR3 wanted = chances(0.05);
        ship.AutoGimbal(wanted);
        ship.AutoRCS(wanted);
        const double *l = ship.levels;
        printf("%s\n{", i ? "," : "");
        print("spin", ship.spin), printf(", "), print("change", ship.change), printf(", ");
        print("wanted", wanted), printf(", "), print("angles", ship.gimbal_pos);
        for (int engine = 0; engine < 3; engine++)
            printf(", "), print(engine ? engine > 1 ? "top" : "right" : "left",
                                ship.main_engines[engine]);
        printf(", "), print("booster_left", left.direction);
        printf(", "), print("booster_right", right.direction), printf(", ");
        print("thrusters", _V(l[THGROUP_ATT_PITCHUP] - l[THGROUP_ATT_PITCHDOWN],
                              l[THGROUP_ATT_YAWLEFT] - l[THGROUP_ATT_YAWRIGHT],
                              l[THGROUP_ATT_BANKRIGHT] - l[THGROUP_ATT_BANKLEFT]));
        printf("}");
    }
    printf("\n]");
}

int main()
{
    radius = 6.37101e6, mass = 5.973698968e24, period = 86164.10132;
    printf("{\n");
    wings();
    printf(",\n");
    levels();
    printf(",\n");
    limiter();
    printf(",\n");
    aims();
    printf(",\n");
    inclinations();
    printf(",\n");
    gimbals();
    printf("\n}\n");
}
