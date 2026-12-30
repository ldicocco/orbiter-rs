// Golden-vector generator for the instruments of the Shuttle-A: the attitude against a frame,
// the ball that shows it, the tapes with their wheels, and the levers on drums.
//
// The Makefile cuts the functions out of the ship's sources, unchanged. The classes below are
// what these need to run: a ship and a planet with given numbers, and a mesh in memory.

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <math.h>
#include <algorithm>
#include <vector>

using std::max;
using std::min;

#define PI 3.14159265358979323846
#define PI05 1.57079632679489661923
#define PI2 6.28318530717958647693
#define RAD (PI / 180.0)
#define DEG (180.0 / PI)

typedef unsigned int DWORD, UINT;
typedef unsigned short WORD;
typedef void *OBJHANDLE, *NAVHANDLE, *SURFHANDLE, *MESHHANDLE, *DOCKHANDLE;
typedef union { double data[3]; struct { double x, y, z; }; } VECTOR3;
typedef union {
    double data[9];
    struct { double m11, m12, m13, m21, m22, m23, m31, m32, m33; };
} MATRIX3;
inline double posangle(double angle)
{
    double a = fmod(angle, PI2);
    return (a >= 0.0 ? a : a + PI2);
}
#include "Vectors.inc"

struct NTVERTEX { float x, y, z, nx, ny, nz, tu, tv; };
struct MESHGROUP { NTVERTEX Vtx[400]; };
struct ELEMENTS { double a, e; };
enum { FRAME_HORIZON };
enum { TRANSMITTER_NONE, TRANSMITTER_VOR, TRANSMITTER_VTOL, TRANSMITTER_ILS, TRANSMITTER_IDS,
       TRANSMITTER_XPDR };
struct VESSEL;
struct NAVDATA {
    int type;
    struct { OBJHANDLE hVessel; DOCKHANDLE hDock; } ids;
    struct { OBJHANDLE hVessel; } xpdr;
    struct { OBJHANDLE hBase; } vtol;
    struct { OBJHANDLE hPlanet; double lng, lat; } vor;
};

// ---------------------------------------------------------------- the ship and its world

static MATRIX3 tilt, turned; // the axes of the planet: its equator, and as it is turned

struct VESSEL {
    MATRIX3 axes;
    VECTOR3 position, velocity, spin;
    double ground_speed, altitude, climb, highest, lowest;
    ELEMENTS orbit;
    void GetRotationMatrix(MATRIX3 &r) const { r = axes; }
    OBJHANDLE GetGravityRef() const { return (OBJHANDLE)this; }
    OBJHANDLE GetSurfaceRef() const { return (OBJHANDLE)this; }
    void GetRelativePos(OBJHANDLE, VECTOR3 &p) const { p = position; }
    void GetRelativeVel(OBJHANDLE, VECTOR3 &v) const { v = velocity; }
    void GetGlobalPos(VECTOR3 &p) const { p = position; }
    void GetGlobalVel(VECTOR3 &v) const { v = velocity; }
    void GetAngularVel(VECTOR3 &w) const { w = spin; }
    NAVHANDLE GetNavSource(int) const { return 0; }
    void GetDockParams(DOCKHANDLE, VECTOR3 &, VECTOR3 &, VECTOR3 &) const {}
    double GetGroundspeed() const { return ground_speed; }
    double GetAltitude() const { return altitude; }
    bool GetAirspeedVector(int, VECTOR3 &v) const { v = _V(0, climb, 0); return true; }
    void GetApDist(double &r) const { r = highest; }
    void GetPeDist(double &r) const { r = lowest; }
    void GetElements(OBJHANDLE, ELEMENTS &el, double) const { el = orbit; }
};
typedef VESSEL VESSEL3;

static const double RADIUS = 6.37101e6, MASS = 5.973698968e24;
static double oapiGetSimStep() { return 1e6; } // Everything arrives at once.
static double oapiGetSimTime() { return 0.0; }
static double oapiGetSize(OBJHANDLE) { return RADIUS; }
static double oapiGetMass(OBJHANDLE) { return MASS; }
static double oapiGetPlanetPeriod(OBJHANDLE) { return 1.0; }
static void oapiGetPlanetObliquityMatrix(OBJHANDLE, MATRIX3 *r) { *r = tilt; }
static void oapiGetRotationMatrix(OBJHANDLE, MATRIX3 *r) { *r = turned; }
static void oapiGetNavData(NAVHANDLE, NAVDATA *) {}
static void oapiGetNavPos(NAVHANDLE, VECTOR3 *) {}
static void oapiGetGlobalVel(OBJHANDLE, VECTOR3 *) {}
static VESSEL *oapiGetVesselInterface(OBJHANDLE) { return 0; }
static char *oapiDebugString() { static char text[256]; return text; }
struct Copy { int x, y, from_x, from_y; };
static std::vector<Copy> copies;
static void oapiBlt(SURFHANDLE, SURFHANDLE, int x, int y, int from_x, int from_y, int, int)
{
    copies.push_back({x, y, from_x, from_y});
}

// ---------------------------------------------------------------- the instruments

class AttitudeReference {
public:
    AttitudeReference(const VESSEL *vessel);
    void SetProjMode(int);
    void SetMode(int);
    void SetTgtmode(int);
    void SetNavid(int);
    const MATRIX3 &GetFrameRotMatrix() const;
    const VECTOR3 &GetEulerAngles() const;
    void SetEulerOffset(const VECTOR3 &);
    bool GetTgtEulerAngles(VECTOR3 &) const;
    void SetTgtOffset(const VECTOR3 &);
    void PostStep(double, double, double);

private:
    const VESSEL *v;
    int projmode, mode, tgtmode, navid;
    mutable MATRIX3 R;
    mutable VECTOR3 euler, tgteuler = {{0, 0, 0}};
    VECTOR3 euler_offs, tgt_offs;
    mutable VECTOR3 tgt_rvel, tgt_ppos;
    mutable double tgt_ptime;
    mutable bool valid_axes, valid_euler, valid_tgteuler, have_tgteuler;
};

struct PanelElement {
    VESSEL3 *vessel;
    MESHGROUP *grp = 0;
    DWORD vtxofs = 0, count = 0;
    // Each element has a mesh of its own here, but the two parts of the ball have one each.
    void AddGeometry(MESHHANDLE mesh, DWORD part, const NTVERTEX *vtx, DWORD n, const WORD *, DWORD)
    {
        if (grp != (MESHGROUP *)mesh + part) count = 0;
        grp = (MESHGROUP *)mesh + part;
        vtxofs = count;
        memcpy(grp->Vtx + count, vtx, n * sizeof(NTVERTEX));
        count += n;
    }
};
struct InstrSpd : PanelElement {
    int psmin = 100000;
    void AddMeshData2D(MESHHANDLE, DWORD);
    bool Redraw2D(SURFHANDLE);
};
struct InstrAlt : PanelElement {
    int pamin = 100000;
    void AddMeshData2D(MESHHANDLE, DWORD);
    bool Redraw2D(SURFHANDLE);
};
struct InstrVS : PanelElement {
    int pvmin = 100000;
    void AddMeshData2D(MESHHANDLE, DWORD);
    bool Redraw2D(SURFHANDLE);
};
struct ADIBall : PanelElement {
    AttitudeReference *aref;
    int layout = 0;
    double rho_curr = 0, tht_curr = 0, phi_curr = 0, tgtx_curr = 0, tgty_curr = 0;
    VECTOR3 *ballvtx0 = 0;
    MESHGROUP *ballgrp, *indgrp;
    DWORD nballvtx, ballofs, rollindofs, prateofs, brateofs, yrateofs, yeofs, peofs, tfofs;
    VECTOR3 peuler, vrot;
    double euler_t = 0;
    bool rate_local = true;
    void AddMeshData2D(MESHHANDLE, DWORD, DWORD);
    void SetLayout(int);
    bool Redraw2D(SURFHANDLE);
    void MakeBall(int, double, NTVERTEX *&, DWORD &, WORD *&, DWORD &);
};
struct SliderPair : PanelElement {
    float bx, by, ry;
    int cidx;
    double sliderlvl[2] = {0, 0};
    void AddMeshData2D(MESHHANDLE, DWORD);
    bool Redraw2D(SURFHANDLE, double level[2]);
    void SetVertices(int, double);
};
#include "Gauges.inc"

// ---------------------------------------------------------------- the output

static const char *comma;

static void corners(const char *name, const MESHGROUP &mesh, int count)
{
    printf("\"%s\": [", name);
    for (int i = 0; i < count; i++) {
        const NTVERTEX &v = mesh.Vtx[i];
        printf("%s[%.9g, %.9g, %.9g, %.9g]", i ? ", " : "", v.x, v.y, v.tu, v.tv);
    }
    printf("]");
}

static void vector(const char *name, const VECTOR3 &v)
{
    printf("\"%s\": [%.17g, %.17g, %.17g], ", name, v.x, v.y, v.z);
}

static void matrix(const char *name, const MATRIX3 &m)
{
    printf("\"%s\": [", name);
    for (int i = 0; i < 9; i++) printf("%s%.17g", i ? ", " : "", m.data[i]);
    printf("], ");
}

// A rotation about an axis that is not one of the three.
static MATRIX3 some(double x, double y, double z, double angle)
{
    VECTOR3 n = unit(_V(x, y, z));
    double s = sin(angle), c = cos(angle), t = 1 - c;
    return _M(t * n.x * n.x + c, t * n.x * n.y - s * n.z, t * n.x * n.z + s * n.y,
              t * n.x * n.y + s * n.z, t * n.y * n.y + c, t * n.y * n.z - s * n.x,
              t * n.x * n.z - s * n.y, t * n.y * n.z + s * n.x, t * n.z * n.z + c);
}

static void balls()
{
    static const VECTOR3 spins[] = {{{0.01, -0.02, 0.05}}, {{-0.3, 0.1, -0.02}}, {{0, 0, 0}}};
    static const VECTOR3 aims[] = {{{0, 0.3, 0.2}}, {{0, -0.8, 2.5}}, {{0, 0, 0}}, {{0, 0.1, 6}}};
    printf("\"ball\": [");
    comma = "";
    tilt = some(1, 0.2, 0.1, 0.41);
    turned = some(1, -3, 0.4, 2.0);
    for (int number = 0; number < 16; number++) {
        VESSEL ship = {};
        ship.axes = some(0.3 + number, 1.0 - 0.4 * number, sin(number), 0.7 * number);
        ship.position = _V(4e6 - 1e6 * number, 2e6, 5e6 - 3e5 * number);
        ship.velocity = _V(-3e3, 1e3 * (number % 5), 6e3);
        ship.spin = spins[number % 3];
        AttitudeReference reference(&ship);
        int layout = number / 4 % 2, mode = number % 4;
        VECTOR3 offset = number % 3 ? _V(0, 0, 0) : _V(0.1, -0.2, 0.3);
        ADIBall ball;
        ball.vessel = &ship;
        ball.aref = &reference;
        static MESHGROUP mesh[2];
        memset(mesh, 0, sizeof(mesh));
        ball.AddMeshData2D(mesh, 0, 1);
        ball.SetLayout(layout);
        reference.SetMode(mode);
        reference.SetEulerOffset(offset);
        reference.SetTgtmode(number / 8);
        reference.SetTgtOffset(aims[number % 4]);
        ball.Redraw2D(0);
        printf("%s\n{\"layout\": %d, \"mode\": %d, \"aims\": %d, ", comma, layout, mode, number / 8);
        matrix("ship", ship.axes);
        vector("position", ship.position);
        vector("velocity", ship.velocity);
        vector("spin", ship.spin);
        vector("offset", offset);
        vector("aim", aims[number % 4]);
        matrix("tilt", tilt);
        matrix("turned", turned);
        vector("angles", reference.GetEulerAngles());
        corners("marks", mesh[1], 28);
        // A few places of the ball are enough: all move in the same way.
        printf(", \"places\": [");
        const char *comma2 = "";
        for (int i = 0; i < 325; i += 7) {
            const NTVERTEX &v = mesh[0].Vtx[i];
            printf("%s[%d, %.9g, %.9g, %.9g, %.9g]", comma2, i, v.x, v.y, v.tu, v.tv);
            comma2 = ", ";
        }
        printf("]}");
        comma = ",";
    }
    printf("\n]");
}

template <class Instrument> static void strip(const char *name, VESSEL &ship, double value, int count)
{
    static MESHGROUP mesh;
    memset(&mesh, 0, sizeof(mesh));
    Instrument instrument;
    instrument.vessel = &ship;
    instrument.AddMeshData2D(&mesh, 0);
    printf("%s\n{\"shows\": \"%s\", \"in\": %.17g, \"apsides\": [%.17g, %.17g], \"most\": %.17g, ", comma,
           name, value, ship.lowest - RADIUS, ship.highest - RADIUS,
           ship.orbit.e * sqrt(6.67259e-11 * MASS / (ship.orbit.a * (1 - ship.orbit.e * ship.orbit.e))));
    corners("from", mesh, count);
    copies.clear();
    instrument.Redraw2D(0);
    printf(", \"digits\": [");
    for (size_t i = 0; i < copies.size(); i++)
        printf("%s[%d, %d, %d, %d]", i ? ", " : "", copies[i].x, copies[i].y, copies[i].from_x,
               copies[i].from_y);
    printf("], ");
    corners("out", mesh, count);
    printf("}");
    comma = ",";
}

static void strips()
{
    printf("\"strips\": [");
    comma = "";
    VESSEL ship = {};
    ship.lowest = RADIUS + 1.02e5;
    ship.highest = RADIUS + 2.51e5;
    ship.orbit.a = 0.5 * (ship.lowest + ship.highest);
    ship.orbit.e = (ship.highest - ship.lowest) / (ship.highest + ship.lowest);
    for (double speed : {0.0, 7.2, 39.9, 57.3, 498.0, 996.0, 1003.0, 1999.7, 7654.3, 23456.7}) {
        ship.ground_speed = speed;
        strip<InstrSpd>("speed", ship, speed, 22);
    }
    for (double altitude : {-1234.0, 0.0, 2900.0, 1.034e5, 2.4999e5, 9.997e5, 1.0003e6, 3.6e7}) {
        ship.altitude = altitude;
        strip<InstrAlt>("altitude", ship, altitude, 22);
    }
    for (double climb : {0.0, 12.0, -39.0, 71.5, -85.0, -340.0, 997.0, -1003.0, 4321.0}) {
        ship.climb = climb;
        strip<InstrVS>("climb", ship, climb, 18);
    }
    printf("\n]");
}

static void levers()
{
    printf("\"levers\": [");
    comma = "";
    static const double levels[][2] = {{0, 0}, {0.1, 0.9}, {0.5, 0.5}, {1, 0.3}, {0.77, 1}};
    static const float places[] = {625.5, 697.5, 553.5};
    int number = 0;
    for (auto &level : levels) {
        static MESHGROUP mesh;
        memset(&mesh, 0, sizeof(mesh));
        SliderPair pair;
        // As its constructor does it.
        pair.bx = places[number++ % 3];
        pair.by = 370.0f - 152;
        pair.ry = 111;
        pair.cidx = 0;
        pair.AddMeshData2D(&mesh, 0);
        double both[2] = {level[0], level[1]};
        pair.Redraw2D(0, both);
        printf("%s\n{\"center\": %.9g, \"in\": [%.17g, %.17g], ", comma, pair.bx, level[0], level[1]);
        corners("out", mesh, 16);
        printf("}");
        comma = ",";
    }
    printf("\n]");
}

int main()
{
    printf("{\n");
    balls();
    printf(",\n");
    strips();
    printf(",\n");
    levers();
    printf("\n}\n");
}
