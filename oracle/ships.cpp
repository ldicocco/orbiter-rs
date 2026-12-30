// Golden-vector generator for parts of the original's ships.
//
// The modules of the ships need the whole program, so the Makefile cuts single functions out
// of them, unchanged. The classes below are what these need to run.

#include <stdio.h>
#include <math.h>
#include <algorithm>

using std::max;
using std::min;

#define PI 3.14159265358979323846
#define Pi PI
#define RAD (PI / 180.0)
#define DLLEXPORT

typedef unsigned int UINT;
typedef void *OBJHANDLE;
typedef const double *THRUSTER_HANDLE;

struct ATMCONST { double gamma, R; };
static ATMCONST air = {1.4, 286.91};
static const ATMCONST *oapiGetPlanetAtmConstants(OBJHANDLE) { return &air; }

// ---------------------------------------------------------------- the ramjets of the DG-S

struct Vessel {
    double mach, temperature, pressure;
    OBJHANDLE GetAtmRef() const { return &air; }
    double GetMachNumber() const { return mach; }
    double GetAtmTemperature() const { return temperature; }
    double GetAtmPressure() const { return pressure; }
    double GetAtmDensity() const { return pressure / (air.R * temperature); }
    double GetThrusterLevel(THRUSTER_HANDLE level) const { return *level; }
};

struct Scramjet {
    struct THDEF {
        THRUSTER_HANDLE th;
        double Qr, Ai, Tb_max, dmf_max, F, dmf, T[3];
    };
    Vessel *vessel;
    UINT nthdef;
    THDEF **thdef;
    void Thrust(double *F) const;
};
#include "Ramjet.inc"

static void ramjets()
{
    static const double machs[] = {0.0, 0.5, 1.0, 1.7, 2.5, 4.0, 5.5, 7.0, 7.7, 8.2, 9.5};
    static const double airs[][2] = {{288.15, 101325.0}, {216.65, 5474.9}, {226.5, 1197.0},
                                     {250.35, 287.1}, {186.9, 0.184}};
    printf("\"ramjet\": [");
    const char *comma = "";
    for (int model = 0; model < 2; model++)
        for (double mach : machs)
            for (auto &state : airs)
                for (double level : {0.3, 1.0}) {
                    Vessel vessel = {mach, state[0], state[1]};
                    Scramjet::THDEF engine = {&level, SCRAM_FHV[model], SCRAM_INTAKE_AREA,
                                              SCRAM_TEMAX[model], SCRAM_MAX_DMF[model], 0, 0,
                                              {0, 0, 0}};
                    Scramjet::THDEF *engines[] = {&engine};
                    Scramjet both = {&vessel, 1, engines};
                    double thrust = 0.0;
                    both.Thrust(&thrust);
                    printf("%s\n{\"model\": %d, \"in\": [%.17g, %.17g, %.17g, %.17g], "
                           "\"out\": [%.17g, %.17g, %.17g, %.17g, %.17g]}",
                           comma, model, mach, state[0], state[1], level, thrust, engine.dmf,
                           engine.T[0], engine.T[1], engine.T[2]);
                    comma = ",";
                }
    printf("\n]");
}

// ---------------------------------------------------------------- the Shuttle-A

#include "Drag.inc"

struct VECTOR3 { double x, y, z; };
static VECTOR3 _V(double x, double y, double z) { return {x, y, z}; }

struct ShuttleA {
    double pod_angle[2], pod_angle_request[2];
    int anim_pod[2], th_pod[2];
    VECTOR3 direction[2];
    void SetThrusterDir(int thruster, const VECTOR3 &dir) { direction[thruster] = dir; }
    void SetAnimation(int, double) {}
    void TurnPods(double simdt);
};

struct ShuttleA_PL {
    int Parachute_mode;
    double timer;
    int payload_attachment[3];
    bool held, touches;
    double pressure, altitude;
    OBJHANDLE GetAttachmentStatus(int) const { return held ? &air : NULL; }
    double GetDynPressure() const { return pressure; }
    double GetAltitude() const { return altitude; }
    bool GroundContact() const { return touches; }
    void SetDrogueConfig() {}
    void SetParachuteConfig() {}
    void SetPostLandingConfig() {}
    void clbkPostStep(double simt, double simdt, double mjd);
};
#include "Freight.inc"

// What the air does to the hull and to the two parachutes.
static void wings()
{
    typedef void (*Wing)(double, double, double, double *, double *, double *);
    static const struct { const char *name; Wing wing; } wings[] = {
        {"hull", Shuttle_MomentCoeff}, {"small", Drogue_MomentCoeff},
        {"large", Parachute_MomentCoeff}};
    printf("\"wings\": [");
    const char *comma = "";
    for (auto &one : wings)
        for (int degrees = -180; degrees <= 180; degrees += 12)
            for (double mach : {0.3, 0.9, 1.05, 3.0}) {
                double lift, moment, drag;
                one.wing(degrees * RAD, mach, 0, &lift, &moment, &drag);
                printf("%s\n{\"wing\": \"%s\", \"in\": [%d, %.17g], \"out\": [%.17g, %.17g, %.17g]}",
                       comma, one.name, degrees, mach, lift, moment, drag);
                comma = ",";
            }
    printf("\n]");
}

// Two pods on their way to two angles.
static void pods()
{
    ShuttleA ship = {{0.3, 2.5}, {PI / 2, PI / 4}, {0, 1}, {0, 1}, {}};
    printf("\"pods\": [");
    for (int step = 0; step < 40; step++) {
        ship.TurnPods(0.25);
        printf("%s\n{\"angles\": [%.17g, %.17g], \"directions\": [", step ? "," : "",
               ship.pod_angle[0], ship.pod_angle[1]);
        for (int i = 0; i < 2; i++)
            printf("%s[%.17g, %.17g, %.17g]", i ? ", " : "", ship.direction[i].x,
                   ship.direction[i].y, ship.direction[i].z);
        printf("]}");
    }
    printf("\n]");
}

// Containers that fall through different airs. Each case is one fall, second by second.
static void parachutes()
{
    static const struct { double held, altitude, sinking, density, deceleration; } falls[] = {
        {3, 12000, 90, 0.4, 0}, {0, 60000, 900, 0.05, 6}, {5, 4000, 60, 0.9, 0},
        {0, 2500, 20, 1.2, 0}, {2, 30000, 300, 0.0001, 1}};
    printf("\"parachutes\": [");
    const char *comma = "";
    for (auto &fall : falls) {
        ShuttleA_PL box = {};
        double altitude = fall.altitude, speed = fall.sinking;
        printf("%s\n[", comma);
        for (int second = 0; second < 120; second++) {
            box.held = second < fall.held;
            box.altitude = altitude;
            box.pressure = 0.5 * fall.density * speed * speed;
            box.touches = altitude <= 0;
            box.clbkPostStep(0, 1, 0);
            printf("%s[%d, %.17g, %.17g, %d, %d, %.17g]", second ? ", " : "", box.held,
                   box.pressure, altitude, box.touches, box.Parachute_mode, box.timer);
            altitude = max(altitude - speed, 0.0);
            speed = max(speed - fall.deceleration, 50.0);
        }
        printf("]");
        comma = ",";
    }
    printf("\n]");
}

int main()
{
    printf("{\n");
    ramjets();
    printf(",\n");
    wings();
    printf(",\n");
    pods();
    printf(",\n");
    parachutes();
    printf("\n}\n");
}
