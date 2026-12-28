// Golden-vector generator for the planets: where they are, and how they turn.
//
// Compiles the ORIGINAL VSOP87 module (Vsop87.cpp) and three functions of Celbody.cpp that
// the Makefile cuts out (Pol2Crt, UpdatePrecession, UpdateRotation), and dumps their results
// as JSON for the Rust test suite. The parameters come from the original's configuration
// files, and one series is invented here, so that a part of the tests runs without them.

#include <stdio.h>
#include <string.h>
#include <fstream>
#include <string>
#include "Vsop87.h"
#include "Celbody.h"

Orbiter *g_pOrbiter = nullptr;
TimeData td;

void Pol2Crt (double *pol, double *crt, bool dopos, bool dovel);

// ---------------------------------------------------------------- JSON out

static void pd (double x) { printf ("%.17g", x); }
static void key (const char *k) { printf (",\"%s\":", k); }
static void key0 (const char *k) { printf ("\"%s\":", k); }
static void pdn (const double *r, int n)
{
    printf ("[");
    for (int i = 0; i < n; i++) { if (i) printf (","); pd (r[i]); }
    printf ("]");
}

// ---------------------------------------------------------------- the original's files

static std::string config_path (const char *name)
{
    static const char *vsop[] =
        {"Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune", "Sun"};
    std::string base = ORBITER_ROOT_DIR "/Src/Celbody/";
    for (const char *v: vsop) if (!strcmp (v, name)) base += "Vsop87/";
    return base + name + "/Config/" + name + ".cfg";
}

static double item (const char *name, const char *want, double value)
{
    std::ifstream ifs (config_path (name));
    if (!ifs) { fprintf (stderr, "no file for %s\n", name); exit (1); }
    char line[512], k[64];
    double v;
    while (ifs.getline (line, sizeof line))
        if (sscanf (line, " %63[A-Za-z0-9_] = %lf", k, &v) == 2 && !strcmp (k, want)) return v;
    return value;
}

// ---------------------------------------------------------------- VSOP87

// Stands in for the modules of the planets (Earth.cpp, Mars.cpp ...).
struct Planet: public VSOPOBJ {
    Planet (const char *name, char series, double _a0, double _prec, double _interval)
        : VSOPOBJ ((OBJHANDLE)0)
    {
        SetSeries (series);
        if (series == 'E') fmtflag = 0;    // as in Sun.cpp
        a0 = _a0, prec = _prec, interval = _interval;
        if (!ReadData (name)) { fprintf (stderr, "no series for %s\n", name); exit (1); }
    }
    int terms () const
    {
        int n = 0;
        for (int c = 0; c < 3; c++)
            for (int a = 0; a <= nalpha; a++) n += termlen[a][c];
        return n;
    }
    void cartesian (double *r) const
    {
        if (fmtflag & EPHEM_POLAR) Pol2Crt (r, r, true, true);
    }
    void full (double mjd, double *r) { VsopEphem (mjd, r); cartesian (r); }
    void fast (double simt, double *r) { VsopFastEphem (simt, r); cartesian (r); }
};

static void states (Planet &planet, const double *mjd, int n)
{
    key ("terms"); printf ("%d", planet.terms ());
    key ("mjd"); pdn (mjd, n);
    key ("state"); printf ("[");
    for (int i = 0; i < n; i++) {
        double r[6];
        planet.full (mjd[i], r);
        if (i) printf (",");
        pdn (r, 6);
    }
    printf ("]");
}

static const double DATES[] = {51544.5, 61402.25, 15020.0, 88069.5, -321111.0};

static void section_vsop ()
{
    // The mean distances are those in the constructors of the modules.
    static const struct { const char *name; char series; double a0; } list[] = {
        {"Sun", 'E', 1.0}, {"Mercury", 'B', 0.39}, {"Venus", 'B', 0.72}, {"Earth", 'B', 1.0},
        {"Mars", 'B', 1.5}, {"Jupiter", 'B', 5.2}, {"Saturn", 'B', 9.6}, {"Uranus", 'B', 19.2},
        {"Neptune", 'B', 30.1},
    };
    key0 ("vsop"); printf ("[");
    bool first = true;
    for (auto &p: list) {
        double limit = item (p.name, "ErrorLimit", 1e-6);
        double interval = item (p.name, "SamplingInterval", 10.0);
        Planet planet (p.name, p.series, p.a0, limit, interval);
        printf ("%s\n {", first ? "" : ",");
        first = false;
        key0 ("name"); printf ("\"%s\"", p.name);
        key ("mean_distance"); pd (p.a0);
        key ("limit"); pd (limit);
        key ("interval"); pd (interval);
        states (planet, DATES, 5);
        // Interpolated: three times between every two samples, from the date of reference on.
        key ("fast"); printf ("[");
        for (int i = 0; i < 9; i++) {
            double r[6];
            planet.fast (i*interval/3.0, r);
            if (i) printf (",");
            pdn (r, 6);
        }
        printf ("]}");
    }
    printf ("]");
}

// An invented series in the format of the files.
static void section_invented ()
{
    std::string text = "2\n";
    static const int count[3][3] = {{9, 4, 2}, {6, 3, 0}, {8, 5, 1}};
    char line[128];
    for (int c = 0; c < 3; c++)
        for (int a = 0; a < 3; a++) {
            sprintf (line, "%d\n", count[c][a]);
            text += line;
            for (int i = 0; i < count[c][a]; i++) {
                double size = (c == 2 && a == 0 && i == 0) ? 2.0 : 0.3/pow (7.0, i + 2*a + 1);
                sprintf (line, "%.11f %.11f %.11f\n", size, fmod (1.7*(i + 1)*(c + 1) + a, 6.28),
                    i ? 6283.0*i*(1.0 + 0.37*c) + 213.3*a : 0.0);
                text += line;
            }
        }
    std::ofstream ("Config/Invented/Data/Vsop87B.dat") << text;
    key ("invented"); printf ("{");
    key0 ("file"); printf ("\"");
    for (char ch: text) if (ch == '\n') printf ("\\n"); else putchar (ch);
    printf ("\"");
    key ("mean_distance"); pd (2.0);
    key ("cases"); printf ("[");
    static const double limits[] = {1e-2, 1e-4, 1e-7};
    for (int i = 0; i < 3; i++) {
        Planet planet ("Invented", 'B', 2.0, limits[i], 100.0);
        printf ("%s{", i ? "," : "");
        key0 ("limit"); pd (limits[i]);
        states (planet, DATES, 5);
        printf ("}");
    }
    printf ("]}");
}

// ---------------------------------------------------------------- precession and rotation

static void section_rotation ()
{
    static const char *list[] = {"Sun", "Earth", "Moon", "Mars", "Venus", "Jupiter", "Saturn",
        "Uranus", "Phobos", "Deimos", "Triton", "Vesta"};
    key ("rotation"); printf ("[");
    bool first = true;
    for (const char *name: list) {
        CelestialBody body;
        body.rot_T   = item (name, "SidRotPeriod", 1e100);
        body.Dphi    = item (name, "SidRotOffset", 0.0);
        body.eps_rel = item (name, "Obliquity", 0.0);
        body.Lrel0   = item (name, "LAN", 0.0);
        body.mjd_rel = item (name, "LAN_MJD", 51544.5);
        body.prec_T  = item (name, "PrecessionPeriod", 0.0);
        body.eps_ref = item (name, "PrecessionObliquity", 0.0);
        body.lan_ref = item (name, "PrecessionLAN", 0.0);
        double epoch = (item (name, "Epoch", 2000.0) - 2000.0)*365.25 + 51544.5;
        double params[] = {body.rot_T, body.Dphi, body.eps_rel, body.Lrel0, body.mjd_rel,
            body.prec_T, body.eps_ref, body.lan_ref, epoch};
        printf ("%s\n {", first ? "" : ",");
        first = false;
        key0 ("name"); printf ("\"%s\"", name);
        key ("params"); pdn (params, 9);
        key ("cases"); printf ("[");
        for (int i = 0; i < 4; i++) {
            CelestialBody b (body);
            double seconds = 12345.678*i;
            b.Begin (DATES[i], epoch);
            td.SimT1 = seconds, td.MJD1 = DATES[i] + seconds/86400.0;
            b.UpdatePrecession ();
            b.UpdateRotation ();
            printf ("%s{", i ? "," : "");
            key0 ("mjd0"); pd (DATES[i]);
            key ("seconds"); pd (seconds);
            key ("obliquity"); pd (b.eps_ecl);
            key ("node"); pd (b.lan_ecl);
            key ("angle"); pd (b.rotation);
            key ("matrix"); pdn (b.sv.R.data, 9);
            printf ("}");
        }
        printf ("]}");
    }
    printf ("]");
}

int main ()
{
    printf ("{");
    section_vsop ();
    section_invented ();
    section_rotation ();
    printf ("}\n");
    return 0;
}
