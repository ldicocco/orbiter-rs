// Golden-vector generator for the flight recorder.
//
// FlightRecorder.cpp needs the whole program, so the Makefile cuts the functions out of it that
// write, read and play the track of one ship, unchanged. The classes below are what they need
// to run: a planet that turns, and a ship that is where an equation says.

#include <math.h>
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <strings.h>
#include <algorithm>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <string>
#include <vector>
#include "Vecmat.h"

using namespace std;

typedef uint32_t DWORD;
#define Pi 3.14159265358979323846
#define Pi2 (2.0 * Pi)
#define TRACENEW
#define dCHECK(test, msg, ...)
#define _strnicmp strncasecmp
#define _stricmp strcasecmp

const double max_step = 2.0;
const double att_step = 1.0;
const double EPS = 1e-8;
static double Tofs = 0.0, MJDofs = 0.0;
double RecordingSpeed = 1.0, WarpDelay = 0.0;

enum { FLIGHTSTATUS_UNDEFINED, FLIGHTSTATUS_LANDED, FLIGHTSTATUS_FREEFLIGHT };

struct { double SimT0, SimT1, SysT1, MJD0, iSimDT; } td;

struct Orbiter {
    struct Config {
        struct { int RecordPosFrame, RecordAttFrame; bool bSysInterval; } CfgRecPlayPrm;
    } config;
    Config *Cfg() { return &config; }
} orbiter, *g_pOrbiter = &orbiter;

static char *trim_string(char *s)
{
    while (*s == ' ') s++;
    for (int i = strlen(s) - 1; i >= 0 && strchr(" \t\r\n", s[i]); i--) s[i] = 0;
    return s;
}

// A planet at the origin that turns about the y axis.
struct CelestialBody {
    const char *name;
    double period, offset;
    StateVectors state;
    const char *Name() const { return name; }
    double RotT() const { return period; }
    const StateVectors *S0() const { return &state; }
    const StateVectors *S1() const { return &state; }
    const Matrix &GRot() const { return state.RotM(); }
    const Vector &GPos() const { return state.Pos(); }
    const Vector &GVel() const { return state.Vel(); }
    void TurnTo(double t)
    {
        double r = offset + Pi2 * t / period, c = cos(r), s = sin(r);
        state.SetRot(Matrix(c, 0, -s, 0, 1, 0, s, 0, c));
    }
    Vector GlobalToLocal(const Vector &p) const { return tmul(GRot(), p - GPos()); }
    void LocalToEquatorial(const Vector &p, double &lng, double &lat, double &rad) const
    {
        rad = p.length(), lng = atan2(p.z, p.x), lat = asin(p.y / rad);
    }
    void GlobalToEquatorial(const Vector &p, double &lng, double &lat, double &rad) const
    {
        LocalToEquatorial(GlobalToLocal(p), lng, lat, rad);
    }
} planet = {"Earth", 86164.10132, 1.25};

struct PlanetarySystem {
    CelestialBody *GetGravObj(int) { return &planet; }
    CelestialBody *GetGravObj(const char *, bool) { return &planet; }
} psys, *g_psys = &psys;

#include "RecordTypes.inc"

struct ThrustSpec { double level; };
struct Vessel;
struct SuperVessel {
    Vessel *GetVessel(int) { return nullptr; }
    void SetStateFromComponent(StateVectors *, int) {}
} *supervessel = nullptr;
Vessel *vfocus = nullptr;

struct Vessel {
    string name;
    StateVectors state;
    const StateVectors *S0() const { return &state; }
    StateVectors *S1() { return &state; }
    int fstatus;
    CelestialBody *cbody = &planet;
    struct { CelestialBody *ref = &planet; } sp;
    std::vector<ThrustSpec *> m_thruster;
    bool el_valid;

    ifstream *FRatc_stream;
    bool bRequestPlayback, bFRplayback, bFRrecord;
    FRecord frec_last, *frec;
    char *FRfname = nullptr;
    int nfrec, cfrec;
    FRecord_att *frec_att, frec_att_last;
    int nfrec_att, cfrec_att;
    double frec_last_syst, frec_att_last_syst;
    double *frec_eng;
    DWORD nfrec_eng;
    double frec_eng_simt;

    void FRecorder_Reset();
    void FRecorder_Activate(bool, const char *, bool);
    void FRecorder_Save(bool force = false);
    void FRecorder_SaveEvent(const char *, const char *);
    void FRecorder_Clear();
    bool FRecorder_Read(const char *);
    void FRecorder_Play();
};

void Euler2Quaternion(double *a, Quaternion &q, int frm);
#include "Recorder.inc"

// ---------------------------------------------------------------- the flight

// A ship on an inclined circle, which turns about two of its axes. Until `launch` it stands on
// the ground instead.
static void fly(Vessel &ship, double t, double launch)
{
    const double r = 6.8e6, n = sqrt(3.986e14 / (r * r * r)), tilt = 0.9;
    planet.TurnTo(t);
    ship.fstatus = t < launch ? FLIGHTSTATUS_LANDED : FLIGHTSTATUS_FREEFLIGHT;
    if (t < launch) {
        double lng = -1.4, lat = 0.5, radius = 6.371e6;
        Vector place(radius * cos(lat) * cos(lng), radius * sin(lat),
                     radius * cos(lat) * sin(lng));
        double v = Pi2 / planet.period * radius * cos(lat);
        Vector ground(-v * sin(lng), 0, v * cos(lng));
        ship.state.SetPos(mul(planet.GRot(), place));
        ship.state.SetVel(mul(planet.GRot(), ground));
        ship.state.SetRot(planet.GRot());
    } else {
        double a = n * t, c = cos(a), s = sin(a);
        Vector pos(r * c, r * s * sin(tilt), r * s * cos(tilt));
        Vector vel(-r * n * s, r * n * c * sin(tilt), r * n * c * cos(tilt));
        ship.state.SetPos(pos);
        ship.state.SetVel(vel);
        // It turns quickly for a while, and then slowly.
        double yaw = 0.3 * sin(t / 20) + 0.002 * t, roll = t < 60 ? 0.05 * t : 3.0;
        Matrix R(cos(yaw), 0, -sin(yaw), 0, 1, 0, sin(yaw), 0, cos(yaw));
        R.postmul(Matrix(cos(roll), -sin(roll), 0, sin(roll), cos(roll), 0, 0, 0, 1));
        ship.state.SetRot(R);
    }
    ship.m_thruster[0]->level = t < launch + 3 ? 0 : t < 40 ? min(1.0, (t - launch) / 20) : 0;
    ship.m_thruster[1]->level = min(1.0, 0.5 + 0.003 * (t - launch));
}

static void print_vector(const char *name, const Vector &v)
{
    printf("\"%s\": [%.17g, %.17g, %.17g]", name, v.x, v.y, v.z);
}

static void print_file(const char *name, const char *file, bool last = false)
{
    printf("   \"%s\": [", name);
    ifstream in(file);
    string line;
    for (bool first = true; getline(in, line); first = false)
        printf("%s\n    \"%s\"", first ? "" : ",", line.c_str());
    printf("]%s\n", last ? "" : ",");
}

static void section(const char *name, int frame, double launch, double warp, bool last)
{
    orbiter.config.CfgRecPlayPrm = {frame, frame, warp > 1};
    Vessel ship;
    ship.name = name;
    ThrustSpec main, hover;
    ship.m_thruster = {&main, &hover};
    ship.frec_eng = nullptr;
    filesystem::create_directories("Flights/oracle");
    td = {0, 0, 0, 55000.5, 0};
    ship.FRecorder_Reset();
    ship.bFRrecord = false;
    ship.FRecorder_Activate(true, "oracle", false);
    const double step = 0.125;
    const int steps = 800;
    for (int i = 1; i <= steps; i++) {
        td.SysT1 = i * step;
        td.SimT1 = i * step * warp;
        fly(ship, td.SimT1, launch);
        ship.FRecorder_Save(i == steps);
    }
    printf("  \"%s\": {\n   \"launch\": %.17g, \"warp\": %.17g, \"steps\": %d,\n", name, launch,
           warp, steps);
    string path = string("Flights/oracle/") + name;
    print_file("pos", (path + ".pos").c_str());
    print_file("att", (path + ".att").c_str());
    print_file("atc", (path + ".atc").c_str());

    Vessel copy;
    copy.name = name;
    copy.FRecorder_Reset();
    copy.FRecorder_Read("oracle");
    copy.fstatus = FLIGHTSTATUS_FREEFLIGHT;
    printf("   \"play\": [\n");
    const double end = steps * step * warp;
    for (int i = 0; i < 40; i++) {
        double t = launch + (end - launch) * (i + 0.37) / 40;
        td.SimT1 = t;
        planet.TurnTo(t);
        copy.FRecorder_Play();
        const Quaternion &q = copy.state.RotQ();
        printf("    {\"t\": %.17g, ", t);
        print_vector("pos", copy.state.Pos());
        printf(", ");
        print_vector("vel", copy.state.Vel());
        printf(", \"q\": [%.17g, %.17g, %.17g, %.17g]}%s\n", q.qvx, q.qvy, q.qvz, q.qs,
               i == 39 ? "" : ",");
    }
    printf("   ]\n  }%s\n", last ? "" : ",");
}

int main()
{
    printf("{\n \"spin\": [%.17g, %.17g],\n \"flights\": {\n", planet.period, planet.offset);
    section("ground", 1, 5.0, 1.0, false);
    section("stars", 0, 0.0, 1.0, false);
    section("warp", 1, 0.0, 100.0, true);
    printf(" }\n}\n");
}
