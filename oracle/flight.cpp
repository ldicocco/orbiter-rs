// Golden-vector generator for ships in the air and on the ground.
//
// Vessel.cpp needs the whole program, so the Makefile cuts the functions out of it that
// compute forces, unchanged, and the lift functions of the ShuttlePB and the Delta-glider out
// of their modules. The class below is what they need to run.

#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <algorithm>
#include <vector>
#include "Vecmat.h"

using std::max;
using std::min;

#ifndef RAD
#define RAD (3.14159265358979323846 / 180.0)
#endif
#define PI 3.14159265358979323846

typedef unsigned int UINT;
typedef uint32_t DWORD;

// OrbiterAPI.h, VesselAPI.h
enum AIRFOIL_ORIENTATION { LIFT_VERTICAL, LIFT_HORIZONTAL, FORCE_AND_MOMENT };
enum AIRCTRL_TYPE { AIRCTRL_ELEVATOR, AIRCTRL_RUDDER, AIRCTRL_AILERON, AIRCTRL_FLAP,
                    AIRCTRL_ELEVATORTRIM, AIRCTRL_RUDDERTRIM };
enum { AIRCTRL_AXIS_AUTO, AIRCTRL_AXIS_YPOS, AIRCTRL_AXIS_YNEG, AIRCTRL_AXIS_XPOS,
       AIRCTRL_AXIS_XNEG };

struct VESSEL {};
struct VECTOR3 { double x, y, z; };
static VECTOR3 _V(double x, double y, double z) { return {x, y, z}; }
static VECTOR3 operator-(const VECTOR3 &a) { return {-a.x, -a.y, -a.z}; }

typedef void (*AirfoilCoeffFunc)(double, double, double, double *, double *, double *);
typedef void (*AirfoilCoeffFuncEx)(VESSEL *, double, double, double, void *, double *, double *,
                                   double *);
typedef void (*AirfoilCoeffFuncEx2)(VESSEL *, VECTOR3, double, double, double, double, double,
                                    void *, double *, double *, double *, double *, double *,
                                    double *);
typedef double (*LiftCoeffFunc)(double);

#define DLLEXPORT
#include "Drag.inc"

struct ShuttlePB {
    static void vlift(VESSEL *, double, double, double, void *, double *, double *, double *);
    static void hlift(VESSEL *, double, double, double, void *, double *, double *, double *);
};
#include "Lift.inc"

struct AirfoilSpec {
    int version;
    AIRFOIL_ORIENTATION align;
    Vector ref;
    AirfoilCoeffFunc cf;
    void *context;
    double c, S, A;
};
struct CtrlsurfSpec {
    AIRCTRL_TYPE ctrl;
    Vector ref;
    int axis;
    double area, dCl;
};
struct DragElementSpec {
    Vector ref;
    const double *drag;
    double factor;
};

struct { double SimDT, iSimDT, SimT1, SysT0; } td;

// ---------------------------------------------------------------- the ground

typedef int16_t INT16;
typedef void *OBJHANDLE;
#define Pi 3.14159265358979323846
#define Pi2 (2.0 * Pi)
#define Pi05 (0.5 * Pi)
#define LOG2 1.44269504088896340736
#define OBJTP_PLANET 4
#define dCHECK(test, msg, ...)

struct GraphicsClient {
    void clbkFilterElevation(OBJHANDLE, int, int, int, double, INT16 *) {}
};
struct Orbiter {
    GraphicsClient *GetGraphicsClient() { return nullptr; }
} orbiter, *g_pOrbiter = &orbiter;

struct ElevationManager;
struct ElevationTile {
    INT16 *data = nullptr;
    const ElevationManager *mgr;
    int lvl, ilat, ilng, tgtlvl;
    double latmin, latmax, lngmin, lngmax, last_access = 0;
    DWORD quadrants;
    int lat0, lng0, nmlidx;
    void Clear() { data = nullptr; }
};

// A ball that does not turn.
struct CelestialBody {
    double radius;
    StateVectors state;
    double Size() const { return radius; }
    int Type() const { return 0; }
    StateVectors InterpolateState(double) const { return state; }
    void LocalToEquatorial(const Vector &p, double &lng, double &lat, double &rad) const
    {
        rad = p.length(), lng = atan2(p.z, p.x), lat = asin(p.y / rad);
    }
};
struct Planet : CelestialBody {
    ElevationManager *ElevMgr() const { return nullptr; }
};

// One tile with invented heights, which the test makes again.
static const int elev_grid = 256, elev_stride = elev_grid + 3;
static INT16 heights[elev_stride * elev_stride];
struct ElevationManager {
    int mode = 2, maxlvl = 14;
    double elev_res = 0.5;
    const CelestialBody *cbody;
    int level, row, column;
    mutable std::vector<ElevationTile> *local_cache = nullptr;
    bool TileIdx(double, double, int, int *, int *) const;
    double Elevation(double, double, int, std::vector<ElevationTile> *, Vector * = nullptr,
                     int * = nullptr) const;
    bool HasElevationTile(int, int, int) const { return false; }
    INT16 *LoadElevationTile(int lvl, int ilat, int ilng, double) const
    {
        return lvl == level && ilat == row && ilng == column ? heights : nullptr;
    }
    bool LoadElevationTile_mod(int, int, int, double, INT16 *) const { return false; }
};
#include "Elevation.inc"

struct WindPrm {};
struct SurfParam {
    double atmrho, atmM, airspd, dynp;
    Vector airvel_ship, groundvel_ship, surfnml;
    double elev = 0, alt;
    Matrix L2H;
    // The part of SurfParam::Set that the forces of the ground need.
    void Set(const StateVectors &s, const StateVectors &ps, const CelestialBody *body,
             std::vector<ElevationTile> *, WindPrm *)
    {
        double lng, lat, rad;
        Vector p(tmul(ps.RotM(), s.Pos() - ps.Pos()));
        body->LocalToEquatorial(p, lng, lat, rad);
        alt = rad - body->Size();
        double slng = sin(lng), clng = cos(lng), slat = sin(lat), clat = cos(lat);
        L2H = Matrix(-slng, 0, clng, clat * clng, slat, clat * slng, -slat * clng, clat,
                     -slat * slng);
        surfnml = Vector(0, 1, 0);
        groundvel_ship = tmul(s.RotM(), s.Vel() - ps.Vel());
    }
};
struct TOUCHDOWNVTX {
    VECTOR3 pos;
    double stiffness, damping, mu, mu_lng;
};
struct TOUCHDOWN_VTX {
    Vector pos;
    double stiffness, damping, mu, mu_lng, compression;
};
static Vector MakeVector(const VECTOR3 &v) { return Vector(v.x, v.y, v.z); }
struct Float3 { float x, y, z; };
struct CollisionDebug {
    bool active;
    Float3 contactPt, normal, impulseDir, leverArm;
    double depth, impulseMag, showTime;
};

struct Vessel {
    StateVectors state;
    const StateVectors *S0() const { return &state; }
    struct { VESSEL *v; } modIntf = {nullptr};
    SurfParam sp;
    double size, mass;
    Vector pmi, cs, rdrag, Flin_add, Amom_add;
    AirfoilSpec *airfoil[2];
    DWORD nairfoil = 0;
    CtrlsurfSpec *ctrlsurf[5];
    DWORD nctrlsurf = 0;
    struct { double curr; } ctrlsurf_level[6];
    DragElementSpec *dragel[3];
    DWORD ndragel = 0;
    bool bCWexplicit = false;
    double vd_forw, vd_side, vd_vert, wingfactor = 2.8;
    double trim_scale = 0, pitch_moment_scale = 0, bank_moment_scale = 0;
    LiftCoeffFunc LiftCoeff = nullptr;
    double Lift = 0, Drag = 0, SideForce = 0;

    void AddForce(const Vector &F, const Vector &r)
    {
        Flin_add += F, Amom_add += crossp(F, r);
    }
    void UpdateAerodynamicForces();
    void UpdateAerodynamicForces_OLD();

    const CelestialBody *proxybody = nullptr, *cbody = nullptr;
    mutable std::vector<ElevationTile> etile;
    mutable WindPrm windp;
    TOUCHDOWN_VTX *touchdown_vtx = nullptr;
    DWORD ntouchdown_vtx = 0;
    Vector touchdown_nm, touchdown_cg;
    double cog_elev, wbrake[2], max_wbrake_F = 0;
    bool bDynamicGroundContact = true, bForceActive, m_hullCachePValid;
    mutable double E_comp;
    mutable CollisionDebug m_colDebug;
    mutable int nforcevec, nforcevec_col = 0, forcevecbuf = 0;
    mutable Vector forcevec[1], forcepos[1], col_forcevec[1], col_forcepos[1];
    Vector EulerInv_full(const Vector &tau, const Vector &omega) const
    {
        return Vector((tau.x - (pmi.y - pmi.z) * omega.y * omega.z) / pmi.x,
                      (tau.y - (pmi.z - pmi.x) * omega.z * omega.x) / pmi.y,
                      (tau.z - (pmi.x - pmi.y) * omega.x * omega.y) / pmi.z);
    }
    bool SetTouchdownPoints(const TOUCHDOWNVTX *, DWORD);
    bool AddSurfaceForces(Vector *, Vector *, const StateVectors *, double, double, bool) const;
};
#include "Aerodynamics.inc"
#include "SurfaceForces.inc"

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

// ---------------------------------------------------------------- the ships

static AirfoilSpec wing(AIRFOIL_ORIENTATION align, Vector ref, AirfoilCoeffFuncEx f, double c,
                        double S, double A)
{
    return {1, align, ref, (AirfoilCoeffFunc)f, nullptr, c, S, A};
}

// The numbers of ShuttlePB::clbkSetClassCaps and DeltaGlider::clbkSetClassCaps.
static AirfoilSpec pb_wing = wing(LIFT_VERTICAL, Vector(0, 0, 0), ShuttlePB::vlift, 2, 2, 2.5);
static AirfoilSpec pb_hull = wing(LIFT_HORIZONTAL, Vector(0, 0, 0), ShuttlePB::hlift, 2, 1.5, 2);
static CtrlsurfSpec pb_surfaces[3] = {
    {AIRCTRL_ELEVATOR, Vector(0, 0, -2.5), AIRCTRL_AXIS_XPOS, 1.5, 0.7},
    {AIRCTRL_AILERON, Vector(1, 0, -2.5), AIRCTRL_AXIS_XPOS, 1.5, 0.25},
    {AIRCTRL_AILERON, Vector(-1, 0, -2.5), AIRCTRL_AXIS_XNEG, 1.5, 0.25}};
static AirfoilSpec dg_wing = wing(LIFT_VERTICAL, Vector(0, 0, -0.3), VLiftCoeff, 5, 90, 1.5);
static AirfoilSpec dg_fins = wing(LIFT_HORIZONTAL, Vector(0, 0, -4), HLiftCoeff, 5, 15, 1.5);
static CtrlsurfSpec dg_surfaces[5] = {
    {AIRCTRL_ELEVATOR, Vector(0, 0, -7.2), AIRCTRL_AXIS_XPOS, 1.4, 1.7},
    {AIRCTRL_RUDDER, Vector(0, 0, -7.2), AIRCTRL_AXIS_YPOS, 0.8, 1.7},
    {AIRCTRL_AILERON, Vector(7.5, 0, -7.2), AIRCTRL_AXIS_XPOS, 0.3, 1.7},
    {AIRCTRL_AILERON, Vector(-7.5, 0, -7.2), AIRCTRL_AXIS_XNEG, 0.3, 1.7},
    {AIRCTRL_ELEVATORTRIM, Vector(0, 0, -7.2), AIRCTRL_AXIS_XPOS, 0.3, 1.7}};
static double states[3];
static DragElementSpec dg_drag[3] = {{Vector(0, -1, 0), states, 0.8},
                                     {Vector(0, 0, 8), states + 1, 3},
                                     {Vector(0, 0, -8), states + 2, 4}};

enum Class { PB, DG, BLUNT };
static const char *names[] = {"ShuttlePB", "DeltaGlider", "Carina"};

static void build(Vessel &v, Class which)
{
    if (which == PB) {
        v.size = 3.5, v.mass = 900;
        v.pmi = Vector(2.28, 2.31, 0.79);
        v.cs = Vector(10.5, 15.0, 5.8), v.rdrag = Vector(0.025, 0.025, 0.02);
        v.airfoil[0] = &pb_wing, v.airfoil[1] = &pb_hull, v.nairfoil = 2;
        for (int i = 0; i < 3; i++) v.ctrlsurf[i] = pb_surfaces + i;
        v.nctrlsurf = 3;
    } else if (which == DG) {
        v.size = 10, v.mass = 15000;
        v.pmi = Vector(15.5, 22.1, 7.7);
        v.cs = Vector(53.0, 186.9, 25.9), v.rdrag = Vector(0.10, 0.13, 0.04);
        v.airfoil[0] = &dg_wing, v.airfoil[1] = &dg_fins, v.nairfoil = 2;
        for (int i = 0; i < 5; i++) v.ctrlsurf[i] = dg_surfaces + i;
        for (int i = 0; i < 3; i++) v.dragel[i] = dg_drag + i;
        v.nctrlsurf = 5, v.ndragel = 3;
    } else {
        // Carina.cfg, and Vessel::Setup
        v.size = 5, v.mass = 5000;
        v.pmi = Vector(10, 10, 5);
        v.cs = Vector(2.45, 6.25, 2.45), v.rdrag = Vector(0.01, 0.01, 0.01);
        v.bCWexplicit = true;
        v.vd_forw = v.cs.z * 0.5 * 10, v.vd_vert = v.cs.y * 0.5 * 0.3, v.vd_side = v.cs.x * 0.5 * 5;
    }
}

static void section_air()
{
    printf("\"air\":[");
    for (int i = 0; i < 60; i++) {
        Class which = Class(i % 3);
        Vessel v;
        build(v, which);
        td.SimDT = rndr(0.01, 0.5), td.iSimDT = 1.0 / td.SimDT;
        // Mostly ahead, sometimes in any direction.
        double speed = pow(10.0, rndr(1.0, 3.7));
        Vector way = rnd() < 0.7 ? Vector(rndr(-0.1, 0.1), rndr(-0.5, 0.2), 1) : rndvec(1);
        way.unify();
        v.sp.airvel_ship = way * speed;
        v.sp.airspd = v.sp.airvel_ship.length();
        v.sp.atmrho = pow(10.0, rndr(-6, 0));
        v.sp.atmM = v.sp.airspd / rndr(270, 340);
        v.sp.dynp = 0.5 * v.sp.atmrho * v.sp.airspd * v.sp.airspd;
        v.state.SetAngVel(rndvec(0.3));
        double level[6];
        for (int j = 0; j < 6; j++) v.ctrlsurf_level[j].curr = level[j] = rndr(-1, 1);
        for (int j = 0; j < 3; j++) states[j] = rnd() < 0.5 ? 0.0 : rnd();
        v.UpdateAerodynamicForces();
        printf("%s\n{\"class\":\"%s\"", i ? "," : "", names[which]);
        pd("size", v.size), pd("mass", v.mass), pvec("pmi", v.pmi);
        pd("step", td.SimDT), pvec("velocity", v.sp.airvel_ship);
        pd("density", v.sp.atmrho), pd("mach", v.sp.atmM), pvec("spin", v.state.AngVel());
        printf(",\"controls\":[");
        for (int j = 0; j < 6; j++) printf("%s%.17g", j ? "," : "", level[j]);
        printf("]"), pvec("states", Vector(states[0], states[1], states[2]));
        pvec("force", v.Flin_add), pvec("torque", v.Amom_add);
        pd("lift", v.Lift), pd("drag", v.Drag);
        printf("}");
    }
    printf("]");
}

// The heights of the ground between the points of a tile.
static void section_heights()
{
    for (int i = 0; i < elev_stride * elev_stride; i++) {
        int row = i / elev_stride, column = i % elev_stride;
        heights[i] = (row * row * 7 + column * 13 + row * column * 3) % 401 - 200;
    }
    CelestialBody body;
    body.radius = 6.371e6;
    ElevationManager manager;
    manager.cbody = &body, manager.level = 12;
    manager.row = 87, manager.column = 141;
    double size = Pi / (1 << 8);
    printf(",\n\"heights\":[");
    for (int i = 0; i < 40; i++) {
        double lat = Pi05 - (manager.row + rnd()) * size;
        double lng = (manager.column + rnd()) * size - Pi;
        Vector normal;
        double height = manager.Elevation(lat, lng, 15, nullptr, &normal, nullptr);
        printf("%s\n{\"longitude\":%.17g", i ? "," : "", lng);
        pd("latitude", lat), pd("height", height), pvec("normal", normal);
        printf("}");
    }
    printf("]");
}

// ShuttlePB::clbkSetClassCaps, and DeltaGlider.cpp with its gear down.
static const TOUCHDOWNVTX pb_feet[8] = {
    {{0, -1.5, 2}, 2e4, 1e3, 1.6, 1},     {{-1, -1.5, -1.5}, 2e4, 1e3, 3, 1},
    {{1, -1.5, -1.5}, 2e4, 1e3, 3, 1},    {{-0.5, -0.75, 3}, 2e4, 1e3, 3},
    {{0.5, -0.75, 3}, 2e4, 1e3, 3},       {{-2.6, -1.1, -1.9}, 2e4, 1e3, 3},
    {{2.6, -1.1, -1.9}, 2e4, 1e3, 3},     {{0, 0.3, -3.8}, 2e4, 1e3, 3}};
static const TOUCHDOWNVTX dg_feet[5] = {
    {{0, -2.57, 10}, 1e6, 1e5, 1.6, 0.1}, {{-3.5, -2.57, -1}, 1e6, 1e5, 3, 0.2},
    {{3.5, -2.57, -1}, 1e6, 1e5, 3, 0.2}, {{-8.5, -0.3, -7.05}, 1e7, 1e5, 3},
    {{8.5, -0.3, -7.05}, 1e7, 1e5, 3}};

static void section_ground()
{
    CelestialBody body;
    body.radius = 6.371e6;
    printf(",\n\"ground\":[");
    for (int i = 0; i < 60; i++) {
        Vessel v;
        build(v, Class(i % 2));
        v.SetTouchdownPoints(i % 2 ? dg_feet : pb_feet, i % 2 ? 5 : 8);
        v.proxybody = v.cbody = &body;
        for (int j = 0; j < 2; j++) v.wbrake[j] = rnd() < 0.5 ? 0.0 : rnd();
        double step = rndr(0.002, 0.02);
        // The axes of the horizon, and then a ship that leans a little.
        double lng = rndr(-3, 3), lat = rndr(-1.4, 1.4), dir = rndr(0, 6);
        double slng = sin(lng), clng = cos(lng), slat = sin(lat), clat = cos(lat);
        Vector east(-slng, 0, clng), up(clat * clng, slat, clat * slng);
        Vector north(-slat * clng, clat, -slat * slng);
        double lean = i % 5 ? 0.02 : 0.3;
        Vector z = (north * cos(dir) + east * sin(dir) + up * rndr(-lean, lean)).unit();
        Vector y = up + (east * cos(dir) - north * sin(dir)) * rndr(-lean, lean);
        y = (y - z * dotp(y, z)).unit();
        Vector x = crossp(y, z);
        v.state.SetPos(up * (body.radius + v.cog_elev - rndr(-0.02, 0.15)));
        v.state.SetRot(Matrix(x.x, y.x, z.x, x.y, y.y, z.y, x.z, y.z, z.z));
        double speed = pow(10.0, rndr(-2, 2));
        v.state.SetVel(z * speed + rndvec(0.05 * speed));
        v.state.SetAngVel(rndvec(0.02));
        Vector force(0, 0, 0), torque(0, 0, 0);
        v.AddSurfaceForces(&force, &torque, &v.state, 0, step, true);
        printf("%s\n{\"class\":\"%s\"", i ? "," : "", names[i % 2]);
        pd("mass", v.mass), pvec("pmi", v.pmi), pd("step", step);
        printf(",\"brakes\":[%.17g,%.17g]", v.wbrake[0], v.wbrake[1]);
        pvec("x", x), pvec("y", y), pvec("z", z), pvec("position", v.state.Pos());
        pvec("velocity", v.state.Vel()), pvec("spin", v.state.AngVel());
        pvec("force", force), pvec("torque", torque), pd("elevation", v.cog_elev);
        printf(",\"compression\":[%.17g,%.17g,%.17g]", v.touchdown_vtx[0].compression,
               v.touchdown_vtx[1].compression, v.touchdown_vtx[2].compression);
        printf("}");
    }
    printf("]");
}

int main()
{
    printf("{");
    section_air();
    section_heights();
    section_ground();
    printf("}\n");
    return 0;
}
