// Golden-vector generator for the moon-theory ephemerides.
//
// Compiles the ORIGINAL Lieske GALSAT solution (Lieske.cpp + Galsat.cpp) and
// the TASS 1.7 solution (Tass17.cpp + Satsat.cpp) unmodified, apart from the
// two mechanical patches the Makefile applies (the Windows data paths, and
// renaming the two identically named `InitModule` entry points), and dumps
// the module-level results as JSON for the Rust test suite.
//
// Determinism and cache state. Both theories keep mutable state in globals, which a
// port should not: the Lieske solver caches its rotation matrices for `tolt`
// (1e-4 days) and its great-inequality angles for `tolg` (50 days), and the
// Satsat wrapper keeps the interpolation samples in module globals. Every
// dumped sequence therefore starts in a fresh time slot at least 200 days
// past anything used before, so the C++ globals and the port's per-body
// state take identical code paths.

#include <stdio.h>
#include "OrbiterAPI.h"
#include "CelbodyAPI.h"
#include "Galsat.h"
#include "Satsat.h"

void GalsatInitModule (HINSTANCE hModule);
void SatsatInitModule (HINSTANCE hModule);

// ---------------------------------------------------------------- JSON out

static void pd(double x) { printf("%.17g", x); }
static void key(const char *k) { printf(",\"%s\":", k); }
static void key0(const char *k) { printf("\"%s\":", k); }

static void pstate(const double *r)
{
    printf("[");
    for (int i = 0; i < 6; i++) { if (i) printf(","); pd(r[i]); }
    printf("]");
}

// ---------------------------------------------------------------- harness

// GALOBJ/SATOBJ set ksat and the sampling interval in their subclasses; the
// harness stands in for the per-moon modules (Io.cpp, Mimas.cpp, ...).
struct GalMoon: public GALOBJ {
    GalMoon (int k, double iv): GALOBJ ((OBJHANDLE)0) { ksat = k; interval = iv; }
};
struct SatMoon: public SATOBJ {
    SatMoon (int k, double dt): SATOBJ ((OBJHANDLE)0, k, dt) {}
};

static const double MJD_REF = 51544.5;   // J2000
// each sequence gets its own slot, >= 200 days past the previous one
static const double SLOT_DAYS = 200.0;
static int slot = 0;
static double next_slot () { return ++slot * SLOT_DAYS; }

static int ncase = 0;
static void case_head (const char *theory, const char *mode, int ksat, double interval)
{
    printf("%s\n  {", ncase++ ? "," : "");
    key0("theory"); printf("\"%s\"", theory);
    key("mode"); printf("\"%s\"", mode);
    key("ksat"); printf("%d", ksat);
    key("interval"); pd(interval);
}

// ---- full solutions (clbkEphemeris) ----

// GALOBJ::clbkEphemeris for one satellite over a date range. `chkgal` resets
// the solver's time stamps, which is the state a freshly constructed port
// solver starts from.
static void gal_ephem_case (int ksat, double interval, double step_days, int n)
{
    chkgal();
    GalMoon obj (ksat, interval);
    double mjd0 = MJD_REF + next_slot();
    case_head ("galsat", "ephem", ksat, interval);
    key("t"); printf("[");
    for (int i = 0; i < n; i++) { if (i) printf(","); pd(mjd0 + i*step_days); }
    printf("]");
    key("r"); printf("[");
    for (int i = 0; i < n; i++) {
        double res[12];
        obj.clbkEphemeris (mjd0 + i*step_days, EPHEM_TRUEPOS|EPHEM_TRUEVEL, res);
        if (i) printf(",");
        pstate (res);
    }
    printf("]}");
}

static void sat_ephem_case (int ksat, double interval, double step_days, int n)
{
    SatMoon obj (ksat, interval);
    double mjd0 = MJD_REF + next_slot();
    case_head ("satsat", "ephem", ksat, interval);
    key("t"); printf("[");
    for (int i = 0; i < n; i++) { if (i) printf(","); pd(mjd0 + i*step_days); }
    printf("]");
    key("r"); printf("[");
    for (int i = 0; i < n; i++) {
        double res[12];
        obj.clbkEphemeris (mjd0 + i*step_days, EPHEM_TRUEPOS|EPHEM_TRUEVEL, res);
        if (i) printf(",");
        pstate (res);
    }
    printf("]}");
}

// ---- interpolated solutions (clbkFastEphemeris) ----
//
// `init` mirrors GALOBJ::clbkInit, which primes the samples at t = 0 and
// t = interval; the Satsat wrapper has no such hook.

static void gal_fast_case (int ksat, double interval, bool init, double step, int n)
{
    chkgal();
    GalMoon obj (ksat, interval);
    if (init) obj.clbkInit ((FILEHANDLE)0);
    double t0 = next_slot() * 86400.0;
    case_head ("galsat", "fast", ksat, interval);
    key("init"); printf("%s", init ? "true" : "false");
    key("t"); printf("[");
    for (int i = 0; i < n; i++) { if (i) printf(","); pd(t0 + i*step); }
    printf("]");
    key("r"); printf("[");
    for (int i = 0; i < n; i++) {
        double res[12];
        obj.clbkFastEphemeris (t0 + i*step, EPHEM_TRUEPOS|EPHEM_TRUEVEL, res);
        if (i) printf(",");
        pstate (res);
    }
    printf("]}");
}

static void sat_fast_case (int ksat, double interval, double step, int n)
{
    SatMoon obj (ksat, interval);
    double t0 = next_slot() * 86400.0;
    case_head ("satsat", "fast", ksat, interval);
    key("init"); printf("false");
    key("t"); printf("[");
    for (int i = 0; i < n; i++) { if (i) printf(","); pd(t0 + i*step); }
    printf("]");
    key("r"); printf("[");
    for (int i = 0; i < n; i++) {
        double res[12];
        obj.clbkFastEphemeris (t0 + i*step, EPHEM_TRUEPOS|EPHEM_TRUEVEL, res);
        if (i) printf(",");
        pstate (res);
    }
    printf("]}");
}

// ---- the planets' barycentre offsets ----

static void satbary_case (const char *mode, double step, int n)
{
    double base = next_slot();
    case_head ("satbary", mode, -1, 0.0);
    bool fast = (mode[0] == 'f');
    double t0 = fast ? base*86400.0 : MJD_REF + base;
    key("t"); printf("[");
    for (int i = 0; i < n; i++) { if (i) printf(","); pd(t0 + i*step); }
    printf("]");
    key("r"); printf("[");
    for (int i = 0; i < n; i++) {
        double r[6];
        if (fast) SaturnFastEphemeris (t0 + i*step, r);
        else      SaturnEphemeris (t0 + i*step, r);
        if (i) printf(",");
        pstate (r);
    }
    printf("]}");
}

int main (void)
{
    oracleMJDref() = MJD_REF;
    GalsatInitModule (0);   // cd2com + chkgal
    SatsatInitModule (0);   // ReadData + sample invalidation

    printf("{");
    key0("mjd_ref"); pd(MJD_REF);
    key("nterm"); printf("[");
    for (int i = 0; i < 8; i++) { if (i) printf(","); printf("%d", nterm(i)); }
    printf("]");

    key("cases"); printf("[");

    // GALSAT: the four moons and the Jupiter barycentre offset (ksat 0),
    // full solutions over a few days and interpolated sequences that walk
    // through all four branches of the sample cache
    static const double gal_iv[5] = { 100.0, 100.0, 100.0, 400.0, 300.0 };
    for (int k = 0; k <= 4; k++) {
        gal_ephem_case (k, gal_iv[k], 0.37, 8);
        gal_ephem_case (k, gal_iv[k], 11.0, 6);           // spans a revizg step
        gal_fast_case  (k, gal_iv[k], k != 0, gal_iv[k]/3.0, 12);
        gal_fast_case  (k, gal_iv[k], k != 0, gal_iv[k]*4.0, 6);   // jump branch
        gal_fast_case  (k, gal_iv[k], k != 0, -gal_iv[k]/2.0, 6);  // backwards
    }

    // TASS 1.7: the eight moons (Hyperion, ksat 6, uses its own series)
    static const double sat_iv[8] =
        { 49.0, 99.0, 201.0, 202.0, 391.0, 349.0, 255.0, 721.0 };
    for (int k = 0; k < 8; k++) {
        sat_ephem_case (k, sat_iv[k], 0.53, 8);
        sat_fast_case  (k, sat_iv[k], sat_iv[k]/3.0, 12);
        sat_fast_case  (k, sat_iv[k], sat_iv[k]*4.0, 6);
        sat_fast_case  (k, sat_iv[k], -sat_iv[k]/2.0, 6);
    }

    // Saturn's barycentre offset (Titan + Iapetus, mass weighted)
    satbary_case ("ephem", 1.7, 8);
    satbary_case ("fast", 120.0, 10);

    printf("\n ]\n}\n");
    return 0;
}
