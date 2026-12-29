// Golden-vector generator for the dynamics: integrators, gravity, atmospheres, the Moon.
//
// Compiles the ORIGINAL Orbiter sources unmodified:
//   BodyIntegrator.cpp  (RK2-RK8 / SY2-SY8 linear+angular propagators, Encke)
//   PinesGrav.cpp       (spherical-harmonics gravity, Pines algorithm)
//   TimeData.cpp        (simulation clock / time warp)
//   Vecmat.cpp, Astro.cpp, Element.cpp (as in math.cpp)
//
// BodyIntegrator.cpp is compiled against shim/Rigidbody.h; the environment
// callbacks it needs (GetIntermediateMoments, EulerInv_*) are implemented
// below with a controlled two-body field at the origin plus the ORIGINAL
// gravity-gradient torque formula. Functions marked "copied verbatim" are
// literal copies from the pinned upstream sources (see PORTING.md) because
// their surrounding files cannot be compiled portably in isolation.
//
// The step-driver loops below mirror RigidBody::Update (Rigidbody.cpp) so
// the Rust port can replay them through its own Update path.

#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <string>
#include <vector>
#include <algorithm>
#include "Vecmat.h"
#include "Astro.h"
#include "Orbiter.h"
#include "Element.h"
#include "Rigidbody.h"
// The coefficients that the reader has found are private.
#define private public
#include "PinesGrav.h"
#undef private

#ifndef ORBITER_ROOT_DIR
#error "the Makefile defines ORBITER_ROOT_DIR"
#endif

// globals the compiled originals link against
Orbiter *g_pOrbiter = nullptr;
TimeData td;
char DBG_MSG[256];

static const double M_EARTH = 5.973698968e24;

// ---------------------------------------------------------------- PRNG
// (xorshift64*, fixed seed: deterministic output)

static uint64_t rngstate = 0xC0FFEE0DDBA11ull;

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
    return Vector(rndr(-scale, scale), rndr(-scale, scale), rndr(-scale, scale));
}

// ---------------------------------------------------------------- JSON out

static void pd(double x) { printf("%.17g", x); }

static void pvec(const Vector &v)
{
    printf("["); pd(v.x); printf(","); pd(v.y); printf(","); pd(v.z); printf("]");
}

static void pquat(const Quaternion &q)
{
    printf("["); pd(q.qvx); printf(","); pd(q.qvy); printf(","); pd(q.qvz); printf(","); pd(q.qs); printf("]");
}

static void key(const char *k) { printf(",\"%s\":", k); }
static void key0(const char *k) { printf("\"%s\":", k); }

// ============================================================== RigidBody shim

RigidBody::RigidBody ()
{
    tidaldamp = 0.0;
    el = 0;
    cbody = 0;
    mu = Ggrav * M_EARTH;
}

// Two-body stand-in for PlanetarySystem::Gacc_intermediate: a single point
// mass with gravitational parameter mu fixed at the origin. The torque part
// is copied verbatim from RigidBody::GetIntermediateMoments (Rigidbody.cpp),
// with cbody->InterpolatePosition(tfrac) == origin and
// Ggrav*cbody->Mass() == mu substituted.
void RigidBody::GetIntermediateMoments (Vector &acc, Vector &tau,
    const StateVectors &state, double tfrac, double dt)
{
    double d = state.Pos().length();
    acc = state.Pos() * (-mu/(d*d*d));

    // map cbody into vessel frame
    Vector R0 (tmul (state.RotQ(), -state.Pos()));
    double r0 = R0.length();
    Vector Re = R0/r0;
    double mag = 3.0 * mu / pow(r0,3.0);
    tau.Set (crossp (pmi*Re, Re) * mag);

    // damping of angular velocity
    if (tidaldamp) {
        double damp  = tidaldamp * mag;
        double scale = std::min (damp, dt*0.1);
        if (state.AngVel().x) tau.x -= scale * pmi.x*state.AngVel().x;
        if (state.AngVel().y) tau.y -= scale * pmi.y*state.AngVel().y;
        if (state.AngVel().z) tau.z -= scale * pmi.z*state.AngVel().z;
    }
}

// The acceleration by engines, which Vessel::GetIntermediateMoments_pert adds to what
// follows. Zero except in section_encke_push.
static Vector push (0,0,0);

// Copied from RigidBody::GetIntermediateMoments_pert (Rigidbody.cpp): the NO_GRAV_PERT
// branch is what upstream ships.
void RigidBody::GetIntermediateMoments_pert (Vector &acc, Vector &tau,
    const StateVectors &state_rel, double tfrac, double dt, const CelestialBody *cbody)
{
    acc.Set (0,0,0);
    tau.Set (0,0,0);
    acc += push;
}

// Copied verbatim from RigidBody::EulerInv_full (Rigidbody.cpp)
Vector RigidBody::EulerInv_full (const Vector &tau, const Vector &omega) const
{
    return Vector (
        (tau.x - (pmi.y-pmi.z)*omega.y*omega.z) / pmi.x,
        (tau.y - (pmi.z-pmi.x)*omega.z*omega.x) / pmi.y,
        (tau.z - (pmi.x-pmi.y)*omega.x*omega.y) / pmi.z);
}

// Copied verbatim from RigidBody::EulerInv_simple (Rigidbody.cpp)
Vector RigidBody::EulerInv_simple (const Vector &tau, const Vector &omega) const
{
    return Vector (tau.x/pmi.x, tau.y/pmi.y, tau.z/pmi.z);
}

// ============================================================== harness

static void init_rb (RigidBody &rb, const Vector &pos, const Vector &vel,
                     const Vector &omega, const Vector &rotangles,
                     const Vector &pmi, double tidaldamp)
{
    Matrix R;
    R.Set (rotangles);
    Quaternion q(R);
    rb.S0()->Set (vel, pos, omega, q);
    rb.S1()->Set (*rb.S0());
    rb.acc.Set (0,0,0);
    rb.arot.Set (0,0,0);
    rb.pmi.Set (pmi);
    rb.tidaldamp = tidaldamp;
    rb.cpos.Set (pos);
    rb.cvel.Set (vel);
}

// The integrators expect the accelerations of the moment at which they begin.
static void init_moments (RigidBody &rb, double dt)
{
    Vector tau;
    rb.GetIntermediateMoments (rb.acc, tau, *rb.S0(), 0.0, dt);
    rb.arot.Set (rb.EulerInv_full (tau, rb.S0()->AngVel()));
}

typedef void (RigidBody::*LinAngPropagator)(double, int, int);

static LinAngPropagator method_fn (int m)
{
    switch (m) {
    case 0: return &RigidBody::RK2_LinAng;
    case 1: return &RigidBody::RK4_LinAng;
    case 2: return &RigidBody::RK5_LinAng;
    case 3: return &RigidBody::RK6_LinAng;
    case 4: return &RigidBody::RK7_LinAng;
    case 5: return &RigidBody::RK8_LinAng;
    case 6: return &RigidBody::SY2_LinAng;
    case 7: return &RigidBody::SY4_LinAng;
    case 8: return &RigidBody::SY6_LinAng;
    default: return &RigidBody::SY8_LinAng;
    }
}

static const char *method_name (int m)
{
    static const char *names[10] = {"RK2","RK4","RK5","RK6","RK7","RK8","SY2","SY4","SY6","SY8"};
    return names[m];
}

// One frame of the dynamic branch of RigidBody::Update (Rigidbody.cpp),
// with a fixed propagator and substep count.
static void step_linang (RigidBody &rb, int method, double simdt, int nsub)
{
    Vector tau;
    LinAngPropagator prop = method_fn (method);
    double dt = simdt/nsub;
    rb.S1()->Set (*rb.S0());
    for (int i = 0; i < nsub; i++) {
        ((rb).*(prop)) (dt, nsub, i);
        rb.GetIntermediateMoments (rb.acc, tau, *rb.S1(), (i+1.0)/nsub, dt);
        rb.arot.Set (rb.EulerInv_full (tau, rb.S1()->AngVel()));
    }
    rb.S0()->Set (*rb.S1());   // EndStateUpdate
}

static void pstate (const RigidBody &rb)
{
    printf("{");
    key0("pos"); pvec(rb.S0()->Pos());
    key("vel"); pvec(rb.S0()->Vel());
    key("omega"); pvec(rb.S0()->AngVel());
    key("q"); pquat(rb.S0()->RotQ());
    key("acc"); pvec(rb.acc);
    key("arot"); pvec(rb.arot);
    printf("}");
}

// ---------------------------------------------------------------- sections

static void section_euler ()
{
    printf("\"euler\":[");
    for (int i = 0; i < 8; i++) {
        RigidBody rb;
        rb.pmi.Set (rndr(50,600), rndr(50,600), rndr(50,600));
        Vector tau = rndvec(1e-3), omega = rndvec(0.1);
        if (i) printf(",");
        printf("\n{");
        key0("pmi"); pvec(rb.pmi);
        key("tau"); pvec(tau);
        key("omega"); pvec(omega);
        key("inv_full"); pvec(rb.EulerInv_full (tau, omega));
        key("inv_simple"); pvec(rb.EulerInv_simple (tau, omega));
        // Euler_full copied verbatim from RigidBody::Euler_full (Rigidbody.cpp)
        Vector omegadot = rndvec(1e-3);
        Vector euler_full (
            omegadot.x*rb.pmi.x + (rb.pmi.y-rb.pmi.z)*omega.y*omega.z,
            omegadot.y*rb.pmi.y + (rb.pmi.z-rb.pmi.x)*omega.z*omega.x,
            omegadot.z*rb.pmi.z + (rb.pmi.x-rb.pmi.y)*omega.x*omega.y);
        key("omegadot"); pvec(omegadot);
        key("full"); pvec(euler_full);
        printf("}");
    }
    printf("],\n");
}

static void section_linang ()
{
    // LEO-ish initial state, anisotropic inertia, tidal damping on
    const Vector pos0 (6.8e6, 1.2e5, -3.4e5);
    const Vector vel0 (120.0, 1.1e3, 7.55e3);
    const Vector omega0 (0.02, -0.015, 0.03);
    const Vector rot0 (0.3, -0.2, 0.5);
    const Vector pmi0 (395.0, 559.0, 290.0);
    const double tidaldamp = 20.0;
    const int nsteps = 20, dump_every = 5;

    printf("\"linang\":[");
    bool first = true;
    for (int m = 0; m < 10; m++) {
        for (int v = 0; v < 2; v++) {
            int nsub = (v ? 4 : 1);
            double simdt = 2.0;
            RigidBody rb;
            init_rb (rb, pos0, vel0, omega0, rot0, pmi0, tidaldamp);
            init_moments (rb, simdt/nsub);
            if (!first) printf(",");
            first = false;
            printf("\n{");
            key0("method"); printf("\"%s\"", method_name(m));
            key("simdt"); pd(simdt);
            key("nsub"); printf("%d", nsub);
            key("mu"); pd(rb.mu);
            key("pmi"); pvec(pmi0);
            key("tidaldamp"); pd(tidaldamp);
            key("pos0"); pvec(pos0);
            key("vel0"); pvec(vel0);
            key("omega0"); pvec(omega0);
            key("rot0"); pvec(rot0);
            key("states"); printf("[");
            for (int s = 1; s <= nsteps; s++) {
                step_linang (rb, m, simdt, nsub);
                if (s % dump_every == 0) {
                    if (s > dump_every) printf(",");
                    printf("\n"); pstate(rb);
                }
            }
            printf("]");
            double r = rb.S0()->Pos().length(), vv = rb.S0()->Vel().length2();
            key("energy"); pd(0.5*vv - rb.mu/r);
            printf("}");
        }
    }
    printf("],\n");
}

// SetPropagator copied verbatim from RigidBody::SetPropagator (Rigidbody.cpp),
// with the PROPMODE table built from the CfgPhysicsPrm defaults (Config.cpp)
// after RigidBody::SetupPropagationModes has applied the last-level overrides.
struct PROPMODE { int propidx; double ttgt, atgt, tlim, alim; };
static const int nPropLevel = 4;
static const int PropSubMax = 10;
static const PROPMODE PropMode[nPropLevel] = {
    {0 /*RK2*/, 0.1,   0.2*RAD, 0.5,  1.0*RAD},
    {1 /*RK4*/, 2.0,   2.0*RAD, 10.0, 4.0*RAD},
    {3 /*RK6*/, 20.0,  5.0*RAD, 100.0, 10.0*RAD},
    {5 /*RK8*/, 200.0, 20.0*RAD, 1e20, 1e20},
};

static void set_propagator (const RigidBody &rb, int &plevel, int &nstep)
{
    // 1. Time step limit
    for (plevel = 0; plevel < nPropLevel-1; plevel++)
        if (td.SimDT < PropMode[plevel].tlim)
            break;
    // 2. Angle step limit
    double astep = rb.S0()->AngVel().length()*td.SimDT;
    for (; plevel < nPropLevel-1; plevel++)
        if (astep < PropMode[plevel].alim)
            break;

    nstep = std::min (PropSubMax, (int)ceil (std::max (td.SimDT / PropMode[plevel].ttgt, astep / PropMode[plevel].atgt)));
}

static void section_update_dynamic ()
{
    // full dynamic-branch replica of RigidBody::Update, including propagator
    // selection from the default PropMode table
    static const double simdts[5] = {0.05, 2.0, 30.0, 300.0, 40.0};
    static const double omegascale[5] = {1.0, 1.0, 0.02, 0.002, 3.0};

    printf("\"update_dynamic\":[");
    for (int c = 0; c < 5; c++) {
        const Vector pos0 (6.9e6, -2.0e5, 1.0e5);
        const Vector vel0 (-80.0, 0.9e3, 7.5e3);
        Vector omega0 (0.02*omegascale[c], 0.05*omegascale[c], -0.03*omegascale[c]);
        const Vector rot0 (-0.4, 0.7, 0.1);
        const Vector pmi0 (395.0, 559.0, 290.0);
        RigidBody rb;
        init_rb (rb, pos0, vel0, omega0, rot0, pmi0, 20.0);
        double simdt = simdts[c];
        init_moments (rb, simdt);
        int nsteps = 10;
        int plevel = 0, nsub = 1;
        if (c) printf(",");
        printf("\n{");
        key0("simdt"); pd(simdt);
        key("mu"); pd(rb.mu);
        key("pmi"); pvec(pmi0);
        key("tidaldamp"); pd(20.0);
        key("pos0"); pvec(pos0);
        key("vel0"); pvec(vel0);
        key("omega0"); pvec(omega0);
        key("rot0"); pvec(rot0);
        key("steps"); printf("%d", nsteps);
        td.SimDT = simdt;
        for (int s = 0; s < nsteps; s++) {
            Vector tau;
            set_propagator (rb, plevel, nsub);
            double dt = simdt/nsub;
            rb.S1()->Set (*rb.S0());
            for (int i = 0; i < nsub; i++) {
                ((rb).*(method_fn (PropMode[plevel].propidx))) (dt, nsub, i);
                rb.GetIntermediateMoments (rb.acc, tau, *rb.S1(), (i+1.0)/nsub, dt);
                rb.arot.Set (rb.EulerInv_full (tau, rb.S1()->AngVel()));
            }
            rb.S0()->Set (*rb.S1());
        }
        key("plevel"); printf("%d", plevel);
        key("nsub"); printf("%d", nsub);
        key("final"); pstate(rb);
        printf("}");
    }
    printf("],\n");
}

static void section_encke ()
{
    // stabilised-update replica of RigidBody::Update (Encke branch)
    const Vector pos0 (6.9e6, -1.5e5, 2.2e5);
    const Vector vel0 (-60.0, 0.7e3, 7.52e3);
    const Vector omega0 (0.01, -0.006, 0.014);
    const Vector rot0 (0.2, 0.1, -0.3);
    const Vector pmi0 (395.0, 559.0, 290.0);
    const double simdt = 600.0;
    const int nsteps = 12;
    const double vessel_mass = 1e4;

    RigidBody rb;
    init_rb (rb, pos0, vel0, omega0, rot0, pmi0, 20.0);
    Elements el;
    el.Setup (vessel_mass, M_EARTH, 51544.5);
    rb.el = &el;

    printf("\"encke\":[");
    printf("\n{");
    key0("simdt"); pd(simdt);
    key("mu_body"); pd(rb.mu);
    key("mass_vessel"); pd(vessel_mass);
    key("mjd_ref"); pd(51544.5);
    key("pmi"); pvec(pmi0);
    key("pos0"); pvec(pos0);
    key("vel0"); pvec(vel0);
    key("omega0"); pvec(omega0);
    key("rot0"); pvec(rot0);
    key("states"); printf("[");
    bool stabilised = false;
    double t = 0.0;
    for (int s = 0; s < nsteps; s++) {
        td.SimT0 = t;
        td.SimT1 = t + simdt;
        td.SimDT = simdt;
        Vector tau;
        double dt = simdt;   // nPropSubsteps = 1
        rb.S1()->Set (*rb.S0());
        if (!stabilised) {
            rb.S1()->SetPos (rb.cpos);
            rb.S1()->SetVel (rb.cvel);
            rb.GetIntermediateMoments_pert (rb.acc_pert, tau, *rb.S0(), 0, dt, rb.cbody);
            el.Calculate (rb.cpos, rb.cvel, td.SimT0);
        }
        rb.Encke();
        rb.S1()->SetPos (rb.cpos);   // + cbody->s1->Pos() == origin
        rb.S1()->SetVel (rb.cvel);
        rb.GetIntermediateMoments (rb.acc, tau, *rb.S1(), 1, dt);
        stabilised = true;
        rb.S0()->Set (*rb.S1());
        t += simdt;
        if (s) printf(",");
        printf("\n"); pstate(rb);
    }
    printf("]}");
    printf("],\n");
}

// One stabilised step under a constant push, as from an engine: how far it takes the ship
// away from the ellipse on which it would be without it.
static void section_encke_push ()
{
    const Vector pos0 (6.9e6, -1.5e5, 2.2e5);
    const Vector vel0 (-60.0, 0.7e3, 7.52e3);
    const Vector none (0,0,0);
    const double simdts[] = {1.0, 10.0, 60.0, 600.0};

    push.Set (0.0, 0.01, 0.0);
    printf(",\"encke_push\":{");
    key0("push"); pvec(push);
    key("pos0"); pvec(pos0);
    key("vel0"); pvec(vel0);
    key("mass_body"); pd(M_EARTH);
    key("cases"); printf("[");
    for (int i = 0; i < 4; i++) {
        RigidBody rb;
        init_rb (rb, pos0, vel0, none, none, Vector(1,1,1), 0.0);
        Elements el;
        el.Setup (0.0, M_EARTH, 51544.5);
        rb.el = &el;
        td.SimT0 = 0.0;
        td.SimT1 = td.SimDT = simdts[i];
        el.Calculate (rb.cpos, rb.cvel, td.SimT0);
        Vector pos, vel;
        el.PosVel (pos, vel, td.SimT1);
        rb.Encke();
        if (i) printf(",");
        printf("\n{");
        key0("simdt"); pd(simdts[i]);
        key("away"); pvec(rb.cpos - pos);
        key("faster"); pvec(rb.cvel - vel);
        printf("}");
    }
    printf("]}\n");
    push.Set (0,0,0);
}

static void section_pines ()
{
    static const struct {
        const char *file;
        int cutoff;
        // sample points [km] in the model's right-handed frame
        double pts[6][3];
    } cases[2] = {
        { ORBITER_ROOT_DIR "/GravityModels/egm96_to360.tab", 10,
          {{6500,100,300},{5000,-3000,2000},{100,6600,900},{-4500,4500,1500},
           {8000,0,0},{2000,-2000,-6300}} },
        { ORBITER_ROOT_DIR "/GravityModels/jgl165p1.sha", 10,
          {{1800,50,120},{1200,-900,700},{40,1850,220},{-1300,1300,400},
           {2400,0,0},{600,-600,-1700}} },
    };

    printf("\"pines\":[");
    for (int c = 0; c < 2; c++) {
        PinesGravProp pg (NULL);
        int loaded = 0, maxterms = 0;
        int res = pg.readGravModel ((char*)cases[c].file, cases[c].cutoff, loaded, maxterms);
        if (c) printf(",");
        printf("\n{");
        const char *base = strrchr (cases[c].file, '/');
        key0("file"); printf("\"%s\"", base ? base+1 : cases[c].file);
        key("cutoff"); printf("%d", cases[c].cutoff);
        key("result"); printf("%d", res);
        key("loaded"); printf("%d", loaded);
        key("maxterms"); printf("%d", maxterms);
        key("coeffcutoff"); printf("%u", pg.GetCoeffCutoff());
        key("radius"); printf("%.17g", pg.refRad);
        key("mu"); printf("%.17g", pg.GM);
        key("coefficients"); printf("[");
        for (int n = 0; n <= cases[c].cutoff; n++)
            for (int m = 0; m <= n; m++) {
                int i = PinesGravProp::NM (n, m);
                printf("%s\n[%.17g,%.17g]", i ? "," : "", pg.C[i], pg.S[i]);
            }
        printf("]");
        key("samples"); printf("[");
        for (int i = 0; i < 6; i++) {
            Vector p (cases[c].pts[i][0], cases[c].pts[i][1], cases[c].pts[i][2]);
            Vector g = pg.GetPinesGrav (p, pg.GetCoeffCutoff(), pg.GetCoeffCutoff());
            if (i) printf(",");
            printf("\n{");
            key0("p"); pvec(p);
            key("g"); pvec(g);
            printf("}");
        }
        printf("]}");
    }
    printf("],\n");
}

// ============================================================== gaccpert

// Stand-in for the real CelestialBody with just the accessors that
// SingleGacc_perturbation needs.
class CelestialBody {
public:
    Matrix grot;
    Vector raxis;
    double mass, size;
    std::vector<double> jc;
    PinesGravProp *pines;
    bool complexgrav, pinesflag;

    const Matrix &GRot() const { return grot; }
    double Mass() const { return mass; }
    double Size() const { return size; }
    unsigned int nJcoeff() const { return (unsigned int)jc.size(); }
    double Jcoeff(unsigned int i) const { return jc[i]; }
    Vector RotAxis() const { return raxis; }
    bool UseComplexGravity() const { return complexgrav; }
    bool usePines() const { return pinesflag; }
    unsigned int GetPinesCutoff() const { return pines->GetCoeffCutoff(); }
    Vector pinesAccel(const Vector rposmax, const int maxDegree, const int maxOrder) {
        return pines->GetPinesGrav(rposmax, maxDegree, maxOrder);
    }
};

// Copied verbatim from SingleGacc_perturbation (Psys.cpp) at the pinned
// upstream commit; only the debug-output comment block is elided.
Vector SingleGacc_perturbation (const Vector &rpos, const CelestialBody *body)
{
	// Calculate perturbation of gravitational acceleration due to nonspherical
	// shape of the body.
	// rpos: relative position of 'bodies' wrt. r (global frame)

	Vector dg;

	if (body->UseComplexGravity() && body->usePines()) {

		//Rotate position vector into the planet's local frame
		Matrix rot = body->GRot();
		Vector lpos = -tmul(rot,rpos)/1000.0;

		//Convert to right-handed
		double temp_y;
		temp_y = lpos.y;
		lpos.y = lpos.z;
		lpos.z = temp_y;

		unsigned int maxDegreeOrder = body->GetPinesCutoff();
		//get aceleration vector from spherical harmonics
		{
			//Limit scope of the const cast. the internal state of body.PinesGravProp does need to change when this finction is called.
			CelestialBody* unconstbody = const_cast<CelestialBody*>(body);
			dg = unconstbody->pinesAccel(lpos, maxDegreeOrder, maxDegreeOrder);
		}

		//Convert back to Orbiter's lefthandedness
		temp_y = dg.y;
		dg.y = dg.z;
		dg.z = temp_y;

		//rotate back into global frame
		dg = mul(rot, dg) * 1000.0;

		return dg;
	}
	else if (body->UseComplexGravity() && body->nJcoeff() > 0) {

		const double eps = 1e-10; // perturbation limit
		double d  = rpos.length();
		double Rr = body->Size() / d;
		double Rrn = Rr*Rr;
		double gacc_r = 0.0, gacc_p = 0.0;

		// J2 perturbation term
		double Jn_Rrn = body->Jcoeff(0) * Rrn;  // relative influence of J2 term
		if (fabs (Jn_Rrn) > eps) {
			Vector er (rpos.unit());  // radial unit vector
			Vector loc (tmul (body->GRot(), er));
			double lat = asin(-loc.y), slat = sin(lat), clat = cos(lat); // latitude
			gacc_r += 1.5 * Jn_Rrn * (1.0 - 3.0*slat*slat);
			gacc_p += 3.0 * Jn_Rrn * clat*slat;

			// J3 perturbation term
			if (body->nJcoeff() > 1) {
				Rrn *= Rr;
				Jn_Rrn = body->Jcoeff(1) * Rrn;  // relative influence of J3 term
				if (fabs (Jn_Rrn) > eps) {
					gacc_r += 2.0 * Jn_Rrn * slat * (3.0 - 5.0*slat*slat);
					gacc_p += 1.5 * Jn_Rrn * clat * (-1.0 + 5.0*slat*slat);

					// J4 perturbation term
					if (body->nJcoeff() > 2) {
						Rrn *= Rr;
						Jn_Rrn = body->Jcoeff(2) * Rrn;
						if (fabs (Jn_Rrn) > eps) {
							gacc_r += -0.625 * Jn_Rrn * (3.0 + slat*slat*(-30.0 + 35.0*slat*slat));
							gacc_p += 2.5 * Jn_Rrn * clat*slat * (-3.0 + 7.0*slat*slat);
						}
					}
				}
			}
			double GM = Ggrav * body->Mass();
			double T0 = GM / (d*d);

			Vector ep, ea (crossp (er, body->RotAxis())); // azimuth vector
			double lea = ea.length();
			if (lea > eps) ep.Set (crossp (er, ea/lea));  // polar unit vector
			else ep.Set (0,0,0);
			dg = er * (T0*gacc_r) + ep * (T0*gacc_p);
		}
	}
	return dg;
}

static void section_gaccpert ()
{
    printf("\"gaccpert\":[");

    // case A: J-coefficient path (Earth-like, tilted rotation axis)
    CelestialBody earth;
    Vector tilt (0.4090928023, 0.0, 0.0);   // obliquity-ish rotation
    earth.grot.Set (tilt);
    earth.raxis = mul (earth.grot, Vector(0,1,0));
    earth.mass = M_EARTH;
    earth.size = 6.37101e6;
    earth.jc = {1082.6269e-6, -2.51e-6, -1.60e-6};
    earth.pines = NULL;
    earth.complexgrav = true;
    earth.pinesflag = false;

    // case B: same body but with the Pines model (EGM96, cutoff 10)
    PinesGravProp pg (NULL);
    int loaded = 0, maxterms = 0;
    int res = pg.readGravModel ((char*)(ORBITER_ROOT_DIR "/GravityModels/egm96_to360.tab"), 10, loaded, maxterms);
    CelestialBody earthp (earth);
    earthp.pines = &pg;
    earthp.pinesflag = (res == 0);

    // one-coefficient body (J2 only, identity rotation)
    CelestialBody j2body;
    j2body.grot = IMatrix();
    j2body.raxis = Vector(0,1,0);
    j2body.mass = 7.347673176382784e22;
    j2body.size = 1.738e6;
    j2body.jc = {2.032337e-4};
    j2body.pines = NULL;
    j2body.complexgrav = true;
    j2body.pinesflag = false;

    struct { const char *name; CelestialBody *body; double scale; } cases[3] = {
        {"earth_jcoeff", &earth, 7.0e6},
        {"earth_pines", &earthp, 7.0e6},
        {"moon_j2", &j2body, 2.0e6},
    };

    for (int c = 0; c < 3; c++) {
        if (c) printf(",");
        printf("\n{");
        key0("case"); printf("\"%s\"", cases[c].name);
        key("mass"); pd(cases[c].body->Mass());
        key("size"); pd(cases[c].body->Size());
        key("grot"); printf("[");
        for (int k = 0; k < 9; k++) { if (k) printf(","); pd(cases[c].body->grot.data[k]); }
        printf("]");
        key("jcoeff"); printf("[");
        for (size_t k = 0; k < cases[c].body->jc.size(); k++) { if (k) printf(","); pd(cases[c].body->jc[k]); }
        printf("]");
        key("use_pines"); printf(cases[c].body->pinesflag ? "true" : "false");
        key("samples"); printf("[");
        for (int i = 0; i < 6; i++) {
            // rpos: position of the body relative to the field point
            Vector dir = rndvec(1.0); dir.unify();
            Vector rpos = dir * (cases[c].scale * rndr(1.0, 3.0));
            Vector dg = SingleGacc_perturbation (rpos, cases[c].body);
            if (i) printf(",");
            printf("\n{");
            key0("rpos"); pvec(rpos);
            key("dg"); pvec(dg);
            printf("}");
        }
        printf("]}");
    }
    printf("],\n");
}

// ============================================================== elp82

// implemented by the REAL ELP82.cpp (compiled with the data-path patch,
// see the Makefile)
void ELP82_init ();
int  ELP82_read (double prec);
int  ELP82 (double mjd, double *r);

static void section_elp82 ()
{
    static const double mjds[6] = {51544.5, 51558.2, 52000.0, 55000.25, 60000.0, 61041.7};
    static const double precs[2] = {1e-5, 1e-4}; // Moon.cfg value; coarser truncation

    ELP82_init();
    printf("\"elp82\":[");
    for (int p = 0; p < 2; p++) {
        int res = ELP82_read (precs[p]);
        if (p) printf(",");
        printf("\n{");
        key0("prec"); pd(precs[p]);
        key("read_result"); printf("%d", res);
        key("samples"); printf("[");
        for (int i = 0; i < 6; i++) {
            double r[6];
            ELP82 (mjds[i], r);
            if (i) printf(",");
            printf("\n{");
            key0("mjd"); pd(mjds[i]);
            key("r"); printf("[");
            for (int k = 0; k < 6; k++) { if (k) printf(","); pd(r[k]); }
            printf("]}");
        }
        printf("]}");
    }
    printf("],\n");
}

// ============================================================== atmospheres

#include "EarthAtmJ71G.h"
#include "EarthAtm2006.h"
#include "MarsAtm2006.h"
#include "VenusAtm2006.h"

// simulation state behind the shimmed oapi query functions
double oracle_mjd  = 51544.5;
double oracle_slng = 0.0, oracle_slat = 0.0;

static void atm_samples (ATMOSPHERE *atm, DWORD flag, double lng, double lat,
                         double f107bar, double ap)
{
    static const double alts[19] = {
        0.0, 500.0, 5e3, 11.5e3, 25e3, 40e3, 49e3, 60e3, 80e3, 87.5e3,
        89.9e3, 92e3, 110e3, 200e3, 350e3, 500e3, 900e3, 1500e3, 2400e3
    };
    printf("[");
    for (int i = 0; i < 19; i++) {
        ATMOSPHERE::PRM_IN in;
        in.alt = alts[i]; in.lng = lng; in.lat = lat;
        in.f107bar = f107bar; in.f107 = f107bar; in.ap = ap;
        in.flag = flag | ATMOSPHERE::PRM_ALT;
        ATMOSPHERE::PRM_OUT out;
        atm->clbkParams (&in, &out);
        if (i) printf(",");
        printf("\n{"); key0("alt"); pd(alts[i]);
        key("T"); pd(out.T); key("p"); pd(out.p); key("rho"); pd(out.rho);
        printf("}");
    }
    printf("]");
}

static void section_atmosphere ()
{
    CELBODY2 cb;
    EarthAtmosphere_J71G earth (&cb);
    MarsAtmosphere_2006  mars (&cb);
    VenusAtmosphere_2006 venus (&cb);
    EarthAtmosphere_2006 earth06 (&cb);

    printf("\"atmosphere\":{");

    ATMCONST ac; memset (&ac, 0, sizeof(ac));
    earth.clbkConstants (&ac);
    key0("j71g_consts"); printf("{");
    key0("p0"); pd(ac.p0); key("rho0"); pd(ac.rho0); key("R"); pd(ac.R);
    key("gamma"); pd(ac.gamma); key("altlimit"); pd(ac.altlimit);
    printf("}");

    // case 1: fresh sun-position cache (mjd far from the invalidated cache)
    oracle_mjd = 51544.5; oracle_slng = 2.5007; oracle_slat = -0.4003;
    key("j71g_case1"); printf("{");
    key0("mjd"); pd(oracle_mjd); key("slng"); pd(oracle_slng); key("slat"); pd(oracle_slat);
    key("flag"); printf("%lu", (unsigned long)(ATMOSPHERE::PRM_LNG|ATMOSPHERE::PRM_LAT));
    key("samples"); atm_samples (&earth, ATMOSPHERE::PRM_LNG|ATMOSPHERE::PRM_LAT, 0.3, -1.2, 0.0, 0.0);
    printf("}");

    // case 2: within the hourly cache window (exercises the longitude drift
    // extrapolation against the cached sun position)
    oracle_mjd = 51544.52; oracle_slng = 9.9; oracle_slat = 9.9; // must be ignored
    key("j71g_case2"); printf("{");
    key0("mjd"); pd(oracle_mjd);
    key("samples"); atm_samples (&earth, 0, 0.0, 0.0, 0.0, 0.0);
    printf("}");

    // case 3: cache refresh + explicit space-weather inputs
    oracle_mjd = 51600.0; oracle_slng = -2.9; oracle_slat = 0.1;
    key("j71g_case3"); printf("{");
    key0("mjd"); pd(oracle_mjd); key("slng"); pd(oracle_slng); key("slat"); pd(oracle_slat);
    key("f107bar"); pd(190.0); key("ap"); pd(5.0);
    key("samples"); atm_samples (&earth,
        ATMOSPHERE::PRM_LNG|ATMOSPHERE::PRM_LAT|ATMOSPHERE::PRM_FBR|ATMOSPHERE::PRM_AP,
        -0.8, 0.5, 190.0, 5.0);
    printf("}");

    key("earth2006"); atm_samples (&earth06, 0, 0.0, 0.0, 0.0, 0.0);
    key("mars2006"); atm_samples (&mars, 0, 0.0, 0.0, 0.0, 0.0);
    key("venus2006"); atm_samples (&venus, 0, 0.0, 0.0, 0.0, 0.0);

    printf("},\n");
}

static void section_timedata ()
{
    TimeData t;
    t.Reset (51544.5);

    printf("\"timedata\":{\n");
    key0("mjd_ref"); pd(51544.5);

    // warp ramp: target 100 with 4s delay, variable frame times
    t.SetWarp (100.0, 4.0);
    static const double deltats[10] = {0.016, 0.02, 0.033, 0.05, 0.1, 0.25, 0.5, 1.0, 0.7, 0.016};
    key("steps"); printf("[");
    for (int i = 0; i < 10; i++) {
        t.BeginStep (deltats[i], true);
        if (i) printf(",");
        printf("\n{");
        key0("deltat"); pd(deltats[i]);
        key("simdt"); pd(t.SimDT);
        key("simt1"); pd(t.SimT1);
        key("mjd1"); pd(t.MJD1);
        key("warp"); pd(t.Warp());
        printf("}");
        t.EndStep (true);
    }
    printf("]");

    // fixed-step mode at warp 10 (instant)
    t.SetWarp (10.0, 0.0);
    t.SetFixedStep (0.05);
    key("fixed"); printf("[");
    for (int i = 0; i < 3; i++) {
        t.BeginStep (0.033, true);
        if (i) printf(",");
        printf("{"); key0("simdt"); pd(t.SimDT); key("simt1"); pd(t.SimT1); printf("}");
        t.EndStep (true);
    }
    printf("]");

    // pause: sim time must freeze while sys time advances
    t.BeginStep (0.033, false);
    t.EndStep (false);
    key("paused_simt0"); pd(t.SimT0);
    key("paused_syst0"); pd(t.SysT0);

    // time jump
    key("jump_dt"); pd(t.JumpTo (51545.25));
    key("jump_simt0"); pd(t.SimT0);
    key("jump_mjd0"); pd(t.MJD0);
    printf("}\n");
}

// Every integrator on an eccentric orbit, without rotation, and with the acceleration at
// the start in `acc`, as after a step of the original.
static void section_propagate ()
{
    const Vector pos0 (6.6e6, 1.0e5, -2.0e5);
    const Vector vel0 (150.0, 4.0e3, 7.9e3);
    const Vector zero (0,0,0), one (1,1,1);
    const double simdt = 60.0;

    printf(",\"propagate\":{\n");
    key0("mu"); pd(Ggrav * M_EARTH);
    key("step"); pd(simdt);
    key("pos0"); pvec(pos0);
    key("vel0"); pvec(vel0);
    key("methods"); printf("[");
    for (int m = 0; m < 10; m++) {
        RigidBody rb;
        Vector tau;
        init_rb (rb, pos0, vel0, zero, zero, one, 0.0);
        rb.GetIntermediateMoments (rb.acc, tau, *rb.S0(), 0.0, simdt);
        if (m) printf(",");
        printf("\n{"); key0("method"); printf("\"%s\"", method_name(m));
        key("states"); printf("[");
        for (int s = 1; s <= 100; s++) {
            step_linang (rb, m, simdt, 1);
            if (s == 1 || s == 10 || s == 100) {
                if (s > 1) printf(",");
                printf("{"); key0("steps"); printf("%d", s);
                key("pos"); pvec(rb.S0()->Pos()); key("vel"); pvec(rb.S0()->Vel()); printf("}");
            }
        }
        printf("]}");
    }
    printf("]}\n");
}

// The integrator and the number of substeps that the original's defaults select.
static void section_choice ()
{
    static const double simdts[] = {0.01, 0.1, 0.3, 0.5, 1.0, 9.9, 10.0, 25.0, 99.0, 100.0, 700.0, 1e4};
    static const double turns[] = {0.0, 0.5*RAD, 1.0*RAD, 3.0*RAD, 6.0*RAD, 45.0*RAD};
    printf(",\"choice\":[");
    for (int i = 0; i < 12; i++) {
        for (int k = 0; k < 6; k++) {
            RigidBody rb;
            int plevel, nstep;
            td.SimDT = simdts[i];
            rb.S0()->SetAngVel (Vector (0, turns[k] / simdts[i], 0));
            set_propagator (rb, plevel, nstep);
            if (i || k) printf(",");
            printf("\n{"); key0("simdt"); pd(simdts[i]);
            key("omega"); pd(rb.S0()->AngVel().length());
            key("plevel"); printf("%d", plevel);
            key("nstep"); printf("%d", nstep);
            printf("}");
        }
    }
    printf("]\n");
}

// ============================================================== main

int main()
{
    td.Reset (51544.5);
    printf("{\n");
    section_euler();
    section_linang();
    section_update_dynamic();
    section_encke();
    section_pines();
    section_gaccpert();
    section_elp82();
    section_atmosphere();
    section_timedata();
    section_propagate();
    section_choice();
    section_encke_push();
    printf("}\n");
    return 0;
}
