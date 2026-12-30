// Golden-vector generator for the instruments that the Delta-glider draws with the corners of
// a mesh.
//
// The Makefile cuts the functions out of the ship's sources, unchanged. The classes below are
// what these need to run: a ship that answers with given numbers, and a mesh in memory.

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
#define TRANSMITTER_NONE 0
#define TRANSMITTER_VOR 1
#define TRANSMITTER_ILS 3

typedef unsigned int DWORD;
typedef unsigned short WORD;
typedef void *OBJHANDLE, *NAVHANDLE, *SURFHANDLE, *MESHHANDLE;
struct VECTOR3 { double x, y, z; };
struct NTVERTEX { float x, y, z, nx, ny, nz, tu, tv; };
struct MESHGROUP { NTVERTEX Vtx[200]; };
struct NAVDATA { struct { double appdir; } ils; };
enum { ALTMODE_GROUND, FRAME_HORIZON };

// ---------------------------------------------------------------- the ship and its world

struct Station { DWORD type; double lng, lat, approach; };

struct VESSEL3 {
    double bank, pitch, yaw, altitude, speed, attack, lift, climb;
    VECTOR3 spin, acceleration, torque;
    Station *station;
    double lng, lat;
    double GetBank() { return bank; }
    double GetPitch() { return pitch; }
    double GetYaw() { return yaw; }
    double GetAltitude(int = 0) { return altitude; }
    double GetAirspeed() { return speed; }
    double GetAOA() { return attack; }
    double GetLift() { return lift; }
    bool GetAirspeedVector(int, VECTOR3 &v) { v = {0.0, climb, 0.0}; return true; }
    void GetAngularVel(VECTOR3 &v) { v = spin; }
    void GetAngularAcc(VECTOR3 &v) { v = acceleration; }
    void GetAngularMoment(VECTOR3 &v) { v = torque; }
    NAVHANDLE GetNavSource(int) { return station; }
    OBJHANDLE GetSurfaceRef() { return this; }
    OBJHANDLE GetEquPos(double &a, double &b, double &r) { a = lng; b = lat; r = 1; return this; }
};

static double now = 0.0;
static double oapiGetSimTime() { return now += 10.0; }
static double oapiGetSimStep() { return 1e6; } // Every tape arrives at once.
static double oapiGetSize(OBJHANDLE) { return 6.37101e6; }
static DWORD oapiGetNavType(NAVHANDLE nav) { return ((Station *)nav)->type; }
static void oapiGetNavPos(NAVHANDLE nav, VECTOR3 *p)
{
    *p = {((Station *)nav)->lng, ((Station *)nav)->lat, 0.0};
}
static void oapiGlobalToEqu(OBJHANDLE, const VECTOR3 &p, double *lng, double *lat, double *)
{
    *lng = p.x; *lat = p.y;
}
static void oapiGetNavData(NAVHANDLE nav, NAVDATA *data)
{
    data->ils.appdir = ((Station *)nav)->approach;
}
struct Copy { int x, y, from_x, from_y; };
static std::vector<Copy> copies;
static void oapiBlt(SURFHANDLE, SURFHANDLE, int x, int y, int from_x, int from_y, int, int)
{
    copies.push_back({x, y, from_x, from_y});
}

// ---------------------------------------------------------------- the instruments

struct PanelElement {
    VESSEL3 *vessel;
    MESHGROUP *grp;
    int vtxofs = 0;
    static char *DispStr(double dist, int precision = 4);
    void AddGeometry(MESHHANDLE mesh, DWORD, const NTVERTEX *vtx, DWORD n, const WORD *, DWORD)
    {
        memcpy(((MESHGROUP *)mesh)->Vtx, vtx, n * sizeof(NTVERTEX));
    }
};
struct InstrAtt : PanelElement {
    void Redraw(NTVERTEX *);
    bool Redraw2D(SURFHANDLE);
};
struct InstrHSI : PanelElement {
    double crs = 0.0, navlng, navlat;
    NAVHANDLE nav = 0;
    OBJHANDLE navRef = 0;
    DWORD navType = TRANSMITTER_NONE;
    void Redraw(NTVERTEX *);
    bool Redraw2D(SURFHANDLE);
    void Orthodome(double, double, double, double, double &, double &);
};
struct InstrAOA : PanelElement {
    float ycnt = 311.0f, disph = 118.0f;
    double paoa = 0.0;
    void AddMeshData2D(MESHHANDLE, DWORD);
    void Redraw(NTVERTEX *, NTVERTEX *);
    bool Redraw2D(SURFHANDLE);
};
struct InstrVS : PanelElement {
    SURFHANDLE sf = 0;
    int pvmin = 1000;
    void AddMeshData2D(MESHHANDLE, DWORD);
    void Redraw(NTVERTEX *, NTVERTEX *);
    bool Redraw2D(SURFHANDLE);
};
struct AngRateIndicator : PanelElement {
    static const int nvtx = 63;
    double upt = 0.0, xcnt[3], ycnt[3], zcnt[3];
    double width, *w0 = &width, *cost, *sint;
    NTVERTEX *buffer, **vtx0 = &buffer;
    void ValStr(double, char *);
    void UncoverScale(int, int, double, NTVERTEX *);
    bool Redraw2D(SURFHANDLE);
};
#include "Instruments.inc"

inline VECTOR3 _V(double x, double y, double z) { return {x, y, z}; }
#include "dg_vc_anim.h"

// ---------------------------------------------------------------- the output

static void corners(const char *name, const MESHGROUP &mesh, int count)
{
    printf("\"%s\": [", name);
    for (int i = 0; i < count; i++) {
        const NTVERTEX &v = mesh.Vtx[i];
        printf("%s[%.9g, %.9g, %.9g, %.9g]", i ? ", " : "", v.x, v.y, v.tu, v.tv);
    }
    printf("]");
}

static void horizons()
{
    static const double cases[][5] = {
        {0.0, 0.0, 0.0, 0.0, 0.0},        {0.5, 0.2, 1.0, 1234.5, 98.76},
        {-1.2, -0.6, -2.5, 12.34, 7321.0}, {3.0, 1.5, 6.1, 408123.0, 7650.4},
        {-2.9, -1.4, 3.3, 3.6e7, 999.4},   {0.02, 0.05, 4.712, -12.3, 55.5}};
    printf("\"horizon\": [");
    const char *comma = "";
    for (auto &c : cases) {
        VESSEL3 ship = {c[0], c[1], c[2], c[3], c[4]};
        MESHGROUP mesh = {};
        InstrAtt instrument;
        instrument.vessel = &ship;
        instrument.grp = &mesh;
        instrument.Redraw2D(0);
        printf("%s\n{\"in\": [%.17g, %.17g, %.17g, %.17g, %.17g], ", comma, c[0], c[1], c[2],
               c[3], c[4]);
        corners("out", mesh, 76);
        printf("}");
        comma = ",";
    }
    printf("\n]");
}

static void compasses()
{
    static Station radio = {TRANSMITTER_VOR, -1.40, 0.51, 0.0};
    static Station runway = {TRANSMITTER_ILS, -1.4086, 0.4990, 2.618};
    struct Case { Station *station; double yaw, course, lng, lat, altitude; } cases[] = {
        {0, 0.7, 1.9, 0.0, 0.0, 0.0},         {0, -2.0, 0.0, 0.0, 0.0, 0.0},
        {&radio, 1.0, 1.1, -1.43, 0.49, 3e3}, {&radio, -0.4, 4.4, -1.35, 0.53, 9e3},
        {&radio, 3.0, 2.0, -1.40, 0.55, 9e3}, {&runway, 2.6, 0.0, -1.4100, 0.5015, 1500.0},
        {&runway, 2.4, 0.0, -1.4110, 0.5020, 700.0}, {&runway, 2.7, 0.0, -1.4098, 0.5009, 1100.0}};
    printf("\"compass\": [");
    const char *comma = "";
    for (auto &c : cases) {
        VESSEL3 ship = {};
        ship.yaw = c.yaw;
        ship.altitude = c.altitude;
        ship.station = c.station;
        ship.lng = c.lng;
        ship.lat = c.lat;
        MESHGROUP mesh = {};
        InstrHSI instrument;
        instrument.vessel = &ship;
        instrument.grp = &mesh;
        instrument.crs = c.course;
        instrument.Redraw2D(0);
        double distance = 0.0, bearing = 0.0;
        if (c.station) instrument.Orthodome(c.lng, c.lat, c.station->lng, c.station->lat,
                                            distance, bearing);
        printf("%s\n{\"kind\": %d, \"in\": [%.17g, %.17g, %.17g, %.17g, %.17g], ", comma,
               c.station ? c.station->type : 0, c.yaw, instrument.crs, bearing,
               distance * oapiGetSize(0), c.altitude);
        corners("out", mesh, 44);
        printf("}");
        comma = ",";
    }
    printf("\n]");
}

static void tapes()
{
    printf("\"attack\": [");
    const char *comma = "";
    static const double angles[] = {0.0, 0.01, -0.06, 0.087, 0.2, -0.5, 0.75, -0.784, 1.3, -2.0};
    static const double loads[] = {0.0, 2000.0, -3000.0, 12000.0, 19000.0, -40000.0};
    int number = 0;
    for (double angle : angles) {
        VESSEL3 ship = {};
        ship.attack = angle;
        ship.lift = loads[number++ % 6] * 190.0;
        MESHGROUP mesh = {};
        InstrAOA instrument;
        instrument.vessel = &ship;
        instrument.grp = &mesh;
        instrument.AddMeshData2D(&mesh, 0);
        printf("%s\n{", comma);
        corners("from", mesh, 40);
        instrument.Redraw2D(0);
        printf(",\n\"in\": [%.17g, %.17g], ", angle, ship.lift / 190.0);
        corners("out", mesh, 40);
        printf("}");
        comma = ",";
    }
    printf("\n],\n\"climb\": [");
    comma = "";
    static const double speeds[] = {0.0, 1.26, -9.7, 39.9, -40.0, 41.3, -66.6, 99.94, -123.4, 987.0,
                                    -5432.1, 12345.6, -56789.0, 2e7};
    for (double speed : speeds) {
        VESSEL3 ship = {};
        ship.climb = speed;
        MESHGROUP mesh = {};
        InstrVS instrument;
        instrument.vessel = &ship;
        instrument.grp = &mesh;
        // Where the tape is on the panel. The function that would add it adds nothing.
        for (int i = 0; i < 4; i++) {
            mesh.Vtx[i].x = i % 2 ? 704.0f : 660.0f;
            mesh.Vtx[i].y = i / 2 ? 370.0f : 252.0f;
        }
        printf("%s\n{", comma);
        corners("from", mesh, 24);
        copies.clear();
        instrument.Redraw2D(0);
        printf(",\n\"in\": %.17g, \"digits\": [", speed);
        for (size_t i = 0; i < copies.size(); i++)
            printf("%s[%d, %d, %d, %d]", i ? ", " : "", copies[i].x, copies[i].y,
                   copies[i].from_x, copies[i].from_y);
        printf("],\n");
        corners("out", mesh, 24);
        printf("}");
        comma = ",";
    }
    printf("\n]");
}

static void turns()
{
    // Three scales: the first two are covered to the left and to the right, the third above and
    // below. All have a half-width of 20.
    static const float cover[2][7][2] = {
        {{0, -20}, {-20, -20}, {-20, 21}, {0, -20}, {20, -20}, {20, 21}, {0, 0}},
        {{20, 0}, {20, -20}, {-21, -20}, {20, 0}, {20, 20}, {-21, 20}, {0, 0}}};
    static const float x[] = {1157, 1202, 1242}, y[] = {175, 222, 269};
    NTVERTEX start[63] = {};
    MESHGROUP mesh = {};
    for (int row = 0; row < 3; row++)
        for (int axis = 0; axis < 3; axis++)
            for (int i = 0; i < 7; i++) {
                start[row * 21 + axis * 7 + i].x = x[axis] + cover[axis / 2][i][0];
                start[row * 21 + axis * 7 + i].y = y[row] + cover[axis / 2][i][1];
            }
    static const VECTOR3 cases[][3] = {
        {{0, 0, 0}, {0, 0, 0}, {0, 0, 0}},
        {{0.01, -0.03, 0.2}, {-0.02, 0.05, 0.001}, {3e3, -2e4, 5e5}},
        {{-0.3, 0.004, -1.5}, {0.4, -0.7, 2.5}, {-6e5, 9e2, 40}},
        {{6, 7, -8}, {-0.0018, 0.0017, 0.06}, {-150, 2e6, -4e3}}};
    printf("\"turns\": [");
    const char *comma = "";
    double cost = -1.0, sint = 0.0;
    for (auto &c : cases) {
        VESSEL3 ship = {};
        ship.spin = c[0];
        ship.acceleration = c[1];
        ship.torque = c[2];
        memcpy(mesh.Vtx, start, sizeof(start));
        AngRateIndicator instrument;
        instrument.vessel = &ship;
        instrument.grp = &mesh;
        instrument.buffer = start;
        instrument.width = start[0].x - start[1].x;
        instrument.cost = &cost;
        instrument.sint = &sint;
        for (int i = 0; i < 3; i++) {
            instrument.xcnt[i] = start[6 + i * 7].x;
            instrument.ycnt[i] = start[6 + i * 21].y;
            instrument.zcnt[i] = 0.0;
        }
        printf("%s\n{", comma);
        corners("from", mesh, 63);
        instrument.Redraw2D(0);
        printf(",\n\"in\": [");
        for (int i = 0; i < 3; i++)
            printf("%s%.17g, %.17g, %.17g", i ? ", " : "", c[i].x, c[i].y, c[i].z);
        printf("],\n");
        corners("out", mesh, 63);
        printf("}");
        comma = ",";
    }
    printf("\n]");
}

static void numbers()
{
    static const double values[] = {0.0, 0.04, 9.96, -12.3, 123.45, 999.94, -999.94, 1e3, -1234.5,
                                    9999.0, 12345.0, -99990.0, 123456.0, 999900.0, 1.234e6, -5.6e7,
                                    7.89e8, 1.4e9, 2.5e10, 3.6e11, -4e11, 1e13};
    printf("\"short\": [");
    const char *comma = "";
    for (double value : values) {
        printf("%s\n[%.17g, \"%s\"]", comma, value, PanelElement::DispStr(value));
        comma = ",";
    }
    printf("\n],\n\"signed\": [");
    comma = "";
    for (double value : values) {
        char text[32];
        AngRateIndicator().ValStr(value, text);
        printf("%s\n[%.17g, \"%s\"]", comma, value, text);
        comma = ",";
    }
    printf("\n]");
}

static void places(const char *name, std::vector<VECTOR3> places)
{
    static const char *comma = "";
    printf("%s\n\"%s\": [", comma, name);
    comma = ",";
    for (size_t i = 0; i < places.size(); i++)
        printf("%s[%.17g, %.17g, %.17g]", i ? ", " : "", places[i].x, places[i].y, places[i].z);
    printf("]");
}

// What a hand can touch in the virtual cockpit, with four corners: below and above, each on the
// left and on the right. And what turns there or is pressed, with a place on its axis and the
// direction of the axis.
static void room()
{
    printf("\"room\": {");
#define AREA(name) places(#name " area", {std::begin(name##_mousearea), std::end(name##_mousearea)});
#define HINGE(name) places(#name " hinge", {name##_ref, name##_axis});
#define LEVER(name, ...) places(#name " area", {__VA_ARGS__});
#include "Room.inc"
    printf("\n}");
}

int main()
{
    printf("{\n");
    void (*sections[])() = {horizons, compasses, tapes, turns, numbers, room};
    const char *comma = "";
    for (auto section : sections) {
        printf("%s", comma);
        section();
        comma = ",\n";
    }
    printf("\n}\n");
}
