// Golden-vector generator for the Rust port.
//
// Compiles the ORIGINAL Orbiter sources (Vecmat, Astro, Element, TimeData; see the
// Makefile for the two mechanical patches) and exercises them with deterministic pseudo-random inputs, dumping both
// inputs and outputs as JSON. The Rust test suite replays the inputs and
// asserts its results against the recorded outputs.
//
// Determinism: xorshift64* with a fixed seed; regenerating the file on the
// same original sources yields byte-identical output.

#include <stdio.h>
#include <stdint.h>
#include <time.h>
#include "Vecmat.h"
#include "Astro.h"
#include "Orbiter.h"
#include "Element.h"

// globals Element.cpp links against (see shim/Orbiter.h)
Orbiter *g_pOrbiter = nullptr;
TimeData td;
char DBG_MSG[256];

// ---------------------------------------------------------------- PRNG

static uint64_t rngstate = 0x9E3779B97F4A7C15ull;

static double rnd() // uniform in [0,1)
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
    return Vector(rndr(-scale, scale), rndr(-scale, scale), rndr(-scale, scale));
}

// ---------------------------------------------------------------- JSON out

static void pd(double x) { printf("%.17g", x); }

static void pvec(const Vector &v)
{
    printf("["); pd(v.x); printf(","); pd(v.y); printf(","); pd(v.z); printf("]");
}

static void pvec4(const Vector4 &v)
{
    printf("[");
    for (int i = 0; i < 4; i++) { if (i) printf(","); pd(v.data[i]); }
    printf("]");
}

static void pmat(const Matrix &m)
{
    printf("[");
    for (int i = 0; i < 9; i++) { if (i) printf(","); pd(m.data[i]); }
    printf("]");
}

static void pmat4(const Matrix4 &m)
{
    printf("[");
    for (int i = 0; i < 16; i++) { if (i) printf(","); pd(m.data[i]); }
    printf("]");
}

static void pquat(const Quaternion &q)
{
    printf("["); pd(q.qvx); printf(","); pd(q.qvy); printf(","); pd(q.qvz); printf(","); pd(q.qs); printf("]");
}

static void key(const char *k) { printf(",\"%s\":", k); }
static void key0(const char *k) { printf("\"%s\":", k); }

// ---------------------------------------------------------------- sections

static void section_vector()
{
    printf("\"vector\":[");
    for (int i = 0; i < 24; i++) {
        double scale = (i % 3 == 0 ? 1.0 : i % 3 == 1 ? 1e3 : 1e8);
        Vector a = rndvec(scale), b = rndvec(scale);
        if (i) printf(",");
        printf("\n{");
        key0("a"); pvec(a);
        key("b"); pvec(b);
        key("add"); pvec(a + b);
        key("sub"); pvec(a - b);
        key("neg"); pvec(-a);
        key("mul_s"); pvec(a * 2.5);
        key("mul_v"); pvec(a * b);
        key("div_s"); pvec(a / 2.5);
        key("cross"); pvec(crossp(a, b));
        key("dot"); pd(dotp(a, b));
        key("len"); pd(a.length());
        key("dist"); pd(a.dist(b));
        key("unit"); pvec(a.unit());
        key("xangle"); pd(xangle(a, b));
        printf("}");
    }
    printf("],\n");
}

static void section_matrix()
{
    printf("\"matrix\":[");
    for (int i = 0; i < 12; i++) {
        Vector rot = rndvec(Pi), rot2 = rndvec(Pi);
        Matrix A; A.Set(rot);
        Matrix B; B.Set(rot2);
        Vector v = rndvec(1e3);
        double s = rndr(0.5, 2.0);
        Matrix P(A);
        for (int k = 0; k < 9; k++) P.data[k] += rndr(-1e-4, 1e-4);
        Matrix PO(P); PO.orthogonalise(i % 3);
        Matrix C;
        if (i) printf(",");
        printf("\n{");
        key0("rot"); pvec(rot);
        key("rot2"); pvec(rot2);
        key("A"); pmat(A);
        key("B"); pmat(B);
        key("v"); pvec(v);
        key("s"); pd(s);
        key("matmul"); pmat(A * B);
        key("mat_s"); pmat(A * s);
        key("mulv"); pvec(mul(A, v));
        key("tmulv"); pvec(tmul(A, v));
        key("inv"); pmat(inv(A));
        key("transp"); pmat(transp(A));
        C = A; C.premul(B);   key("premul"); pmat(C);
        C = A; C.postmul(B);  key("postmul"); pmat(C);
        C = A; C.tpremul(B);  key("tpremul"); pmat(C);
        C = A; C.tpostmul(B); key("tpostmul"); pmat(C);
        key("P"); pmat(P);
        key("axis"); printf("%d", i % 3);
        key("ortho"); pmat(PO);
        Quaternion q(A);
        key("q_from_R"); pquat(q);
        printf("}");
    }
    printf("],\n");
}

static void section_qr3()
{
    printf("\"qr3\":[");
    for (int i = 0; i < 8; i++) {
        Matrix M;
        for (int k = 0; k < 9; k++) M.data[k] = rndr(-10.0, 10.0);
        Vector b = rndvec(10.0);
        Matrix a(M);
        Vector c, d, x(b);
        int sing;
        qrdcmp(a, c, d, &sing);
        qrsolv(a, c, d, x);
        if (i) printf(",");
        printf("\n{");
        key0("A"); pmat(M);
        key("b"); pvec(b);
        key("x"); pvec(x);
        key("sing"); printf("%d", sing);
        printf("}");
    }
    printf("],\n");
}

static void section_qr4()
{
    printf("\"qr4\":[");
    for (int i = 0; i < 6; i++) {
        Matrix4 M;
        for (int k = 0; k < 16; k++) M.data[k] = rndr(-10.0, 10.0);
        Vector4 b(rndr(-10, 10), rndr(-10, 10), rndr(-10, 10), rndr(-10, 10));
        // path 1: qrdcmp + qrsolv
        Matrix4 a(M);
        Vector4 c, d, x(b);
        int sing;
        qrdcmp(a, c, d, &sing);
        qrsolv(a, c, d, x);
        // path 2: QRFactorize + QRSolve
        Matrix4 a2(M);
        Vector4 c2, d2, x2;
        QRFactorize(a2, c2, d2);
        QRSolve(a2, c2, d2, b, x2);
        if (i) printf(",");
        printf("\n{");
        key0("A"); pmat4(M);
        key("b"); pvec4(b);
        key("x"); pvec4(x);
        key("sing"); printf("%d", sing);
        key("x2"); pvec4(x2);
        printf("}");
    }
    printf("],\n");
}

static void section_quaternion()
{
    printf("\"quaternion\":[");
    for (int i = 0; i < 12; i++) {
        Vector rotA = rndvec(Pi), rotB = rndvec(Pi);
        Matrix RA; RA.Set(rotA);
        Matrix RB; RB.Set(rotB);
        Quaternion qa(RA), qb(RB), t;
        Vector v = rndvec(10.0);
        Vector omega = rndvec(0.1);
        double u = rnd();
        Matrix Rback; Rback.Set(qa);
        if (i) printf(",");
        printf("\n{");
        key0("RA"); pmat(RA);
        key("RB"); pmat(RB);
        key("qa"); pquat(qa);
        key("qb"); pquat(qb);
        key("v"); pvec(v);
        key("omega"); pvec(omega);
        key("u"); pd(u);
        key("R_back"); pmat(Rback);
        key("qmul"); pquat(qa * qb);
        t = qa; t.premul(qb);   key("premul"); pquat(t);
        t = qa; t.postmul(qb);  key("postmul"); pquat(t);
        t = qa; t.tpostmul(qb); key("tpostmul"); pquat(t);
        t = qa; t += qb;        key("plus_assign"); pquat(t);
        key("mulv"); pvec(mul(qa, v));
        key("tmulv"); pvec(tmul(qa, v));
        t = qa; t.Rotate(omega); key("rotate"); pquat(t);
        key("rot"); pquat(qa.Rot(omega));
        t.interp(qa, qb, u);    key("interp"); pquat(t);
        key("angle"); pd(angle(qa, qb));
        key("dotp"); pd(dotp(qa, qb));
        key("norm2"); pd(qa.norm2());
        printf("}");
    }
    printf("],\n");
}

static void section_state()
{
    printf("\"state\":[");
    for (int i = 0; i < 6; i++) {
        Vector pos = rndvec(1e6), vel = rndvec(1e3), omega = rndvec(0.5);
        Vector rot = rndvec(Pi);
        Matrix R; R.Set(rot);
        Quaternion q(R);
        Vector acc = rndvec(10.0), v = rndvec(1e3), aa = rndvec(0.1), av = rndvec(0.05);
        double dt = rndr(0.01, 1.0);
        StateVectors s;
        s.Set(vel, pos, omega, q);
        s.Advance(dt, acc, v, aa, av);
        if (i) printf(",");
        printf("\n{");
        key0("pos"); pvec(pos);
        key("vel"); pvec(vel);
        key("omega"); pvec(omega);
        key("q"); pquat(q);
        key("dt"); pd(dt);
        key("a"); pvec(acc);
        key("v"); pvec(v);
        key("aa"); pvec(aa);
        key("av"); pvec(av);
        key("pos1"); pvec(s.Pos());
        key("vel1"); pvec(s.Vel());
        key("omega1"); pvec(s.AngVel());
        key("Q1"); pquat(s.RotQ());
        key("R1"); pmat(s.RotM());
        for (int k = 1; k < 100; k++) s.Advance(dt, acc, v, aa, av);
        key("pos100"); pvec(s.Pos());
        key("vel100"); pvec(s.Vel());
        key("omega100"); pvec(s.AngVel());
        key("Q100"); pquat(s.RotQ());
        printf("}");
    }
    printf("],\n");
}

static void section_geom()
{
    printf("\"geom\":[");
    for (int i = 0; i < 8; i++) {
        Vector p1 = rndvec(100), p2 = rndvec(100), p3 = rndvec(100);
        double a, b, c, d;
        PlaneCoeffs(p1, p2, p3, a, b, c, d);
        Vector p = rndvec(100);
        Vector p0 = rndvec(100), sdir = rndvec(1.0);
        Vector r;
        bool ok = LinePlaneIntersect(a, b, c, d, p0, sdir, r);
        Vector rot = rndvec(Pi);
        Matrix M; M.Set(rot);
        Vector Y(M.m21, M.m22, M.m23), Z(M.m31, M.m32, M.m33);
        Matrix R;
        DirRotToMatrix(Z, Y, R);
        if (i) printf(",");
        printf("\n{");
        key0("p1"); pvec(p1);
        key("p2"); pvec(p2);
        key("p3"); pvec(p3);
        key("plane"); printf("["); pd(a); printf(","); pd(b); printf(","); pd(c); printf(","); pd(d); printf("]");
        key("p"); pvec(p);
        key("pp_dist"); pd(PointPlaneDist(p, a, b, c, d));
        key("p0"); pvec(p0);
        key("sdir"); pvec(sdir);
        key("isect_ok"); printf(ok ? "true" : "false");
        key("isect"); pvec(r);
        key("pl_dist"); pd(PointLineDist(p, p0, sdir));
        key("Y"); pvec(Y);
        key("Z"); pvec(Z);
        key("dirrot"); pmat(R);
        printf("}");
    }
    printf("],\n");
}

// Elements constructed from orbital elements: Setup + PosVel + anomaly chains
static void section_element()
{
    static const double M_EARTH = 5.973698968e24;
    static const double M_SUN = 1.98892e30;
    static const double cases[][8] = {
        // a, e, i, theta, omegab, L, M, m
        {7.0e6, 0.0, 0.0, 0.0, 0.0, 1.0, M_EARTH, 1e3},
        {7.0e6, 1e-9, 1e-9, 0.5, 1.0, 2.0, M_EARTH, 1e3},       // circular/equatorial limits
        {8.0e6, 0.1, 0.4, 1.0, 2.0, 3.0, M_EARTH, 2e4},
        {2.0e7, 0.7, 1.2, 4.0, 5.5, 0.3, M_EARTH, 2e4},
        {1.5e11, 0.0167, 8.7e-7, 3.05, 1.79, 1.75, M_SUN, 6e24}, // Earth-like heliocentric
        {-1.0e7, 1.5, 0.9, 2.0, 4.0, 0.5, M_EARTH, 2e4},         // hyperbolic (a < 0)
    };
    static const double times[5] = {0.0, 600.0, 5000.0, 40000.0, -3000.0};
    static const double mas[3] = {0.1, 2.5, -1.3};

    printf("\"element\":[");
    for (int n = 0; n < 6; n++) {
        const double *cs = cases[n];
        Elements el(cs[0], cs[1], cs[2], cs[3], cs[4], cs[5], 51544.5);
        el.Setup(cs[7], cs[6], 51544.5);
        if (n) printf(",");
        printf("\n{");
        key0("a"); pd(cs[0]);
        key("e"); pd(cs[1]);
        key("i"); pd(cs[2]);
        key("theta"); pd(cs[3]);
        key("omegab"); pd(cs[4]);
        key("L0"); pd(cs[5]);
        key("M"); pd(cs[6]);
        key("m"); pd(cs[7]);
        key("mjd"); pd(51544.5);
        key("L"); pd(el.L);
        key("argper"); pd(el.ArgPer());
        key("smi"); pd(el.SMi());
        key("apdist"); pd(el.ApDist());
        key("pedist"); pd(el.PeDist());
        key("orbitT"); pd(el.OrbitT());
        key("p"); pd(el.P());
        key("posvel"); printf("[");
        for (int k = 0; k < 5; k++) {
            Vector pos, vel;
            el.PosVel(pos, vel, times[k]);
            if (k) printf(",");
            printf("{"); key0("t"); pd(times[k]);
            key("pos"); pvec(pos); key("vel"); pvec(vel); printf("}");
        }
        printf("]");
        key("anom"); printf("[");
        for (int k = 0; k < 3; k++) {
            double ea = el.EccAnomaly(mas[k]);
            double ta = el.TrueAnomaly_from_EccAnomaly(ea);
            double ma2 = el.MeanAnomaly_from_EccAnomaly(ea);
            double ea2 = el.EccAnomaly_from_TrueAnomaly(ta);
            if (k) printf(",");
            printf("{"); key0("ma"); pd(mas[k]);
            key("ea"); pd(ea); key("ta"); pd(ta);
            key("ma2"); pd(ma2); key("ea2"); pd(ea2); printf("}");
        }
        printf("]");
        Vector asc, desc;
        bool aok = el.AscendingNode(asc);
        bool dok = el.DescendingNode(desc);
        key("asc"); pvec(asc);
        key("asc_ok"); printf(aok ? "true" : "false");
        key("desc"); pvec(desc);
        key("desc_ok"); printf(dok ? "true" : "false");
        printf("}");
    }
    printf("],\n");
}

// Elements derived from state vectors: Calculate + PosVel round trip
static void section_calculate()
{
    static const double M_EARTH = 5.973698968e24;
    printf("\"calculate\":[");
    for (int n = 0; n < 8; n++) {
        double rmag = rndr(6.6e6, 5.0e7);
        Vector rdir = rndvec(1.0); rdir.unify();
        Vector R = rdir * rmag;
        // velocity: near-orthogonal direction, near-orbital magnitude
        Vector vdir = crossp(rdir, rndvec(1.0)); vdir.unify();
        double vcirc = sqrt(Ggrav * M_EARTH / rmag);
        double vfac = (n == 7 ? 1.9 : rndr(0.7, 1.3)); // last case hyperbolic
        Vector V = vdir * (vcirc * vfac) + rdir * (vcirc * rndr(-0.2, 0.2));
        double simt = rndr(0.0, 1e5);

        Elements el;
        el.Setup(2e4, M_EARTH, 51544.5);
        el.Calculate(R, V, simt);
        bool closed = (el.e < 1.0);
        Vector pos2, vel2;
        el.PosVel(pos2, vel2, simt);

        if (n) printf(",");
        printf("\n{");
        key0("R"); pvec(R);
        key("V"); pvec(V);
        key("simt"); pd(simt);
        key("M"); pd(M_EARTH);
        key("m"); pd(2e4);
        key("a"); pd(el.a);
        key("e"); pd(el.e);
        key("i"); pd(el.i);
        key("theta"); pd(el.theta);
        key("omegab"); pd(el.omegab);
        key("L"); pd(el.L);
        key("argper"); pd(el.ArgPer());
        key("smi"); pd(el.SMi());
        key("pedist"); pd(el.PeDist());
        key("p"); pd(el.P());
        key("radius"); pd(el.Radius());
        key("vel"); pd(el.Vel());
        key("meananm"); pd(el.MeanAnm());
        key("trueanm"); pd(el.TrueAnm());
        key("eccanm"); pd(el.EccAnm());
        key("meanlng"); pd(el.MeanLng());
        key("truelng"); pd(el.TrueLng());
        key("linecc"); pd(el.LinEcc());
        key("mu"); pd(el.Mu());
        key("closed"); printf(closed ? "true" : "false");
        if (closed) {
            key("apdist"); pd(el.ApDist());
            key("orbitT"); pd(el.OrbitT());
            key("peT"); pd(el.PeT());
            key("apT"); pd(el.ApT());
        }
        key("pos2"); pvec(pos2);
        key("vel2"); pvec(vel2);
        printf("}");
    }
    printf("],\n");
}

static void section_astro()
{
    printf("\"astro\":{\n");

    // dates: month is 1-based, matching Orbiter's internal use of struct tm
    static const int dates[][6] = {
        {2000,  1,  1, 12,  0,  0},   // J2000 = MJD 51544.5
        {1999,  8, 11, 11,  3,  7},
        {1969,  7, 20, 20, 17, 40},
        {2026,  8, 20, 17, 30,  0},
        {1582, 10,  4,  0,  0,  0},   // pre-Gregorian branch
        {1600,  2, 29,  6,  0,  0},
        {1858, 11, 17,  0,  0,  0},   // MJD 0
        {2100, 12, 31, 23, 59, 59},
    };
    printf("\"dates\":[");
    for (int i = 0; i < 8; i++) {
        struct tm date;
        date.tm_year = dates[i][0] - 1900;
        date.tm_mon  = dates[i][1];
        date.tm_mday = dates[i][2];
        date.tm_hour = dates[i][3];
        date.tm_min  = dates[i][4];
        date.tm_sec  = dates[i][5];
        double mjd = date2mjd(&date);
        if (i) printf(",");
        printf("\n{");
        key0("y"); printf("%d", dates[i][0]);
        key("mo"); printf("%d", dates[i][1]);
        key("d"); printf("%d", dates[i][2]);
        key("h"); printf("%d", dates[i][3]);
        key("mi"); printf("%d", dates[i][4]);
        key("s"); printf("%d", dates[i][5]);
        key("mjd"); pd(mjd);
        printf("}");
    }
    printf("],\n");

    static const double mjds[] = {
        // note: -149999.5 exercises mjddate's ijd < -100840 branch while keeping
        // tm_wday >= 0 (DateStr indexes wdaystr[tm_wday] unchecked, and a negative
        // weekday is an out-of-bounds read in the original)
        51544.5, 0.0, 40587.0, 61277.729166666668, -149999.5, 86414.999999
    };
    printf("\"mjddates\":[");
    for (int i = 0; i < 6; i++) {
        struct tm *rt = mjddate(mjds[i]);
        if (i) printf(",");
        printf("\n{");
        key0("mjd"); pd(mjds[i]);
        key("y"); printf("%d", rt->tm_year + 1900);
        key("mo"); printf("%d", rt->tm_mon);
        key("d"); printf("%d", rt->tm_mday);
        key("h"); printf("%d", rt->tm_hour);
        key("mi"); printf("%d", rt->tm_min);
        key("s"); printf("%d", rt->tm_sec);
        key("wday"); printf("%d", rt->tm_wday);
        key("datestr"); printf("\"%s\"", DateStr(mjds[i]));
        printf("}");
    }
    printf("],\n");

    printf("\"obliquity\":[");
    static const double jcs[] = {-1.0, -0.5, 0.0, 0.26, 1.0};
    for (int i = 0; i < 5; i++) {
        if (i) printf(",");
        printf("\n{"); key0("jc"); pd(jcs[i]); key("ob"); pd(Obliquity(jcs[i])); printf("}");
    }
    printf("],\n");

    printf("\"equ_ecl\":[");
    for (int i = 0; i < 6; i++) {
        double ob = Obliquity(rndr(-1.0, 1.0));
        double cosob = cos(ob), sinob = sin(ob);
        double ra = rndr(-Pi, Pi), dc = rndr(-Pi05, Pi05);
        double l, b, ra2, dc2;
        Equ2Ecl(cosob, sinob, ra, dc, l, b);
        Ecl2Equ(cosob, sinob, l, b, ra2, dc2);
        if (i) printf(",");
        printf("\n{");
        key0("cosob"); pd(cosob);
        key("sinob"); pd(sinob);
        key("ra"); pd(ra);
        key("dc"); pd(dc);
        key("l"); pd(l);
        key("b"); pd(b);
        key("ra2"); pd(ra2);
        key("dc2"); pd(dc2);
        printf("}");
    }
    printf("],\n");

    // ANCHOR: orthodome
    printf("\"orthodome\":[");
    for (int i = 0; i < 6; i++) {
        double lng1 = rndr(-Pi, Pi), lat1 = rndr(-Pi05, Pi05);
        double lng2 = rndr(-Pi, Pi);
        double lat2 = (i == 5 ? lat1 : rndr(-Pi05, Pi05)); // last case: equal-lat branch
        double dist, dir;
        Orthodome(lng1, lat1, lng2, lat2, dist, dir);
        if (i) printf(",");
        printf("\n{");
        key0("lng1"); pd(lng1);
        key("lat1"); pd(lat1);
        key("lng2"); pd(lng2);
        key("lat2"); pd(lat2);
        key("dist"); pd(Orthodome(lng1, lat1, lng2, lat2));
        key("dist2"); pd(dist);
        key("dir"); pd(dir);
        printf("}");
    }
    printf("],\n");
    // ANCHOR_END: orthodome

    // epochs: the three ways to give a date in a scenario, and centuries for the theories
    printf("\"epochs\":[");
    static const double epochs[] = {51544.5, 0.0, 61402.75, -100840.0};
    for (int i = 0; i < 4; i++) {
        if (i) printf(",");
        printf("\n{");
        key0("mjd"); pd(epochs[i]);
        key("year"); pd(MJD2Jepoch(epochs[i]));
        key("mjd_of_year"); pd(Jepoch2MJD(MJD2Jepoch(epochs[i])));
        key("century"); pd(MJD2JC(epochs[i]));
        printf("}");
    }
    printf("],\n");
    key0("unix_1e9"); pd(MJD((time_t)1000000000));

    // every day from 1303 to 2997, as one number: FNV-1a over the days, months and years
    static const int first = -203000, last = 416000;
    uint64_t hash = 14695981039346656037ull;
    for (int day = first; day < last; day++) {
        struct tm *rt = mjddate(day);
        for (int part : {rt->tm_mday, rt->tm_mon, rt->tm_year + 1900})
            hash = (hash ^ (uint64_t)part) * 1099511628211ull;
    }
    printf(",\n\"calendar\":{\"first\":%d,\"last\":%d,\"hash\":\"%016llx\"}", first, last,
           (unsigned long long)hash);

    // the seconds of 28 December 2026 that do not survive the way to an MJD and back
    int lost = 0;
    for (int second = 0; second < 86400; second++) {
        struct tm date = {};
        date.tm_year = 126, date.tm_mon = 12, date.tm_mday = 28;
        date.tm_hour = second / 3600, date.tm_min = second / 60 % 60, date.tm_sec = second % 60;
        struct tm *rt = mjddate(date2mjd(&date));
        lost += rt->tm_hour * 3600 + rt->tm_min * 60 + rt->tm_sec != second;
    }
    key("lost_seconds"); printf("%d", lost);

    // short distances: points north of a place, by an angle in radians
    printf(",\n\"orthodome_near\":[");
    static const double angles[] = {1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4};
    for (int i = 0; i < 7; i++) {
        double lng = -1.4, lat = 0.5;
        if (i) printf(",");
        printf("\n{");
        key0("angle"); pd(angles[i]);
        key("dist"); pd(Orthodome(lng, lat, lng, lat + angles[i]));
        printf("}");
    }
    printf("]\n");

    printf("},\n");
}

// Copied verbatim from Body.h (EquatorialToLocal), Body.cpp (LocalToEquatorial) and
// Vesselbase.cpp (the matrix L2H in SurfParam::SetLanded): the headers of these files need
// all of Orbiter.
static void EquatorialToLocal (double slng, double clng, double slat, double clat, double rad, Vector &loc)
{ double xz = rad*clat; loc.Set (xz*clng, rad*slat, xz*slng); }

static void LocalToEquatorial (const Vector &loc, double &lng, double &lat, double &rad)
{
	rad = loc.length();
	//loc *= 1.0/rad;
	lng = atan2 (loc.z, loc.x);
	lat = asin  (loc.y / rad);
	//lat = atan  (loc.y / hypot (loc.x, loc.z));
}

static void SetL2H (Matrix &L2H, double slng, double clng, double slat, double clat)
{
	L2H.Set (-slng, 0, clng,
		     clat*clng, slat, clat*slng,
			 -slat*clng, clat, -slat*slng);
}

// Frames: a place on a planet, and its horizon.
static void section_frames()
{
    printf("\"frames\":[");
    for (int i = 0; i < 12; i++) {
        double lng = rndr(-Pi, Pi), lat = rndr(-Pi05, Pi05), rad = rndr(1e6, 1e8);
        double lng2, lat2, rad2;
        Vector loc, v = rndvec(1e3);
        EquatorialToLocal (sin(lng), cos(lng), sin(lat), cos(lat), rad, loc);
        LocalToEquatorial (loc, lng2, lat2, rad2);
        Matrix L2H;
        SetL2H (L2H, sin(lng), cos(lng), sin(lat), cos(lat));
        if (i) printf(",");
        printf("\n{");
        key0("lng"); pd(lng);
        key("lat"); pd(lat);
        key("rad"); pd(rad);
        key("loc"); pvec(loc);
        key("lng2"); pd(lng2);
        key("lat2"); pd(lat2);
        key("rad2"); pd(rad2);
        key("v"); pvec(v);
        key("to_horizon"); pvec(mul(L2H, v));
        key("from_horizon"); pvec(tmul(L2H, v));
        printf("}");
    }
    printf("]\n");
}

static void section_constants()
{
    printf("\"constants\":{\n");
    key0("gravitational_constant"); pd(Ggrav);
    key("speed_of_light"); pd(C0);
    key("light_time_au"); pd(TAUA);
    key("astronomical_unit"); pd(AU);
    key("parsec"); pd(parsec);
    key("mjd_j2000"); pd(MJD2000);
    key("utc_ct_diff"); pd(UTC_CT_diff);
    printf("},\n");
}

// Kepler's equation for the shapes that are hard to solve, each asked for the first time:
// a fresh object does not remember an answer from which it could start.
static void section_kepler()
{
    static const double ecc[] = {0.0, 0.0167, 0.2, 0.6, 0.9, 0.99, 0.9999, 1.0001, 1.01, 1.5, 5.0};
    static const double mas[] = {-3.0, -0.4, -1e-3, 1e-6, 1e-3, 0.05, 0.4, 1.0, 2.0, 3.14, 6.0, 40.0};
    static const double M_EARTH = 5.973698968e24;
    printf(",\"kepler\":[");
    for (int n = 0; n < 11; n++) {
        for (int k = 0; k < 12; k++) {
            Elements el(ecc[n] < 1.0 ? 1e7 : -1e7, ecc[n], 0.0, 0.0, 0.0, 0.0, 51544.5);
            el.Setup(0.0, M_EARTH, 51544.5);
            double ea = el.EccAnomaly(mas[k]);
            if (n || k) printf(",");
            printf("\n{"); key0("e"); pd(ecc[n]);
            key("ma"); pd(mas[k]);
            key("ea"); pd(ea);
            key("ta"); pd(el.TrueAnomaly_from_EccAnomaly(ea));
            printf("}");
        }
    }
    printf("]\n");
}

// ---------------------------------------------------------------- the format of files

static void section_config()
{
    // What the original's GetItemReal and GetItemVector make of a value: sscanf decides.
    static const char *texts[] = {
        "1.5", "-3", "+7.25e3", "1.4D3", "2e", "2e+", "2 eggs", "5067034.512,[s]", ".5", "5.",
        "-.5e-2x", "1 2 3 4", "1\t2", "1,2", "1.2.3", "TRUE", "", "-", ".", "e5", "--1",
        "0001", "1e5 1e-5 1E5",
    };
    printf(",\"config\":[");
    for (size_t i = 0; i < sizeof(texts)/sizeof(texts[0]); i++) {
        double x[3];
        int n = sscanf(texts[i], "%lf%lf%lf", x, x+1, x+2);
        if (i) printf(",");
        printf("\n{\"text\":\"");
        for (const char *c = texts[i]; *c; c++)
            if (*c == '\t') printf("\\t"); else putchar(*c);
        printf("\",\"numbers\":[");
        for (int k = 0; k < n; k++) { if (k) printf(","); pd(x[k]); }
        printf("]}");
    }
    printf("]\n");
}

int main()
{
    // The reference date of the sections with orbital elements.
    td.Reset(51544.5);
    printf("{\n");
    section_constants();
    section_vector();
    section_matrix();
    section_qr3();
    section_qr4();
    section_quaternion();
    section_state();
    section_geom();
    section_element();
    section_calculate();
    section_astro();
    section_frames();
    section_kepler();
    section_config();
    printf("}\n");
    return 0;
}
