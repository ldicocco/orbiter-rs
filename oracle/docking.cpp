// Golden-vector generator for ships that are docked to each other.
//
// Vessel.cpp and SuperVessel.cpp need the whole program, so the Makefile cuts functions out of
// them, unchanged: Vessel::RelDockingPos and the four functions about attached ships, and from
// the class SuperVessel the functions Add, ResetMassAndCG, CalcPMI, ComponentStateVectors and
// GetPMI. The classes below are what they need to run.
//
// A composite begins with one ship and gets the others with Add, which does not mix the
// velocities (Volume 2, Chapter 15). So it gets the common velocity before that.

#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <vector>
#include "Vecmat.h"

typedef unsigned int DWORD;
typedef unsigned int UINT;
#define TRACENEW

struct PortSpec { Vector ref, dir, rot; };

struct Vessel;
struct AttachmentSpec {
    Vector ref, dir, rot;
    bool toparent, loose;
    Vessel *mate;
    AttachmentSpec *mate_attach;
};
enum { FLIGHTSTATUS_FREEFLIGHT, FLIGHTSTATUS_LANDED };
struct Body {
    Vector GPos() const { return Vector(); }
    double Size() const { return 0; }
};

struct SuperVessel;

struct Vessel {
    double mass, tidaldamp;
    Vector pmi;
    std::vector<PortSpec> ports;
    PortSpec *dock[2];
    StateVectors state;
    StateVectors *S0() { return &state; }
    // Rigidbody.h
    Vector AngularMomentum() const
    {
        const Vector &omega = state.AngVel();
        return Vector(pmi.x * omega.x, pmi.y * omega.y, pmi.z * omega.z);
    }
    void SetSuperStruct(SuperVessel *) {}
    void SetComponentState(const StateVectors &, const Vector &) {}
    void UpdateSurfParams() {}
    void RelDockingPos(const Vessel *target, UINT mydid, UINT tgtdid, Vector &P, Matrix &R);

    // What the functions about attached ships need: here a ship has one point of each kind.
    AttachmentSpec *attach = nullptr;
    Matrix attach_rrot;
    Vector attach_rpos, acc, Flin, Amom, Flin_add, Amom_add;
    Body world, *cbody = &world, *proxybody = &world, *proxyplanet = &world;
    int fstatus = FLIGHTSTATUS_FREEFLIGHT, orthoaxis = 0;
    bool bSurfaceContact = false, m_hullCachePValid = false, bFRplayback = false;
    struct { double alt; } sp;
    StateVectors *S1() { return &state; }
    const Matrix &GRot() { return state.RotM(); }
    void RPlace(const Vector &pos, const Vector &vel) { state.SetPos(pos), state.SetVel(vel); }
    void UpdateProxies() {}
    void UpdateMass() {}
    void UpdateAttachments() {}
    bool CheckSurfaceContact() { return false; }
    void FRecorder_CheckEnd() {}
    void InitAttachmentToParent(AttachmentSpec *asc, bool allow_loose = true);
    void SetAttachmentParams(AttachmentSpec *as, const Vector &pos, const Vector &dir, const Vector &rot);
    void UpdatePassive(const StateVectors *parent_s);
    bool DetachFromParent(double v = 0.0);
};
#include "RelDockingPos.inc"
#include "Attachments.inc"

struct SubVesselData {
    Vessel *vessel;
    Vector rpos;
    Matrix rrot;
    Quaternion rq;
};

struct SuperVessel {
    int nv = 0;
    SubVesselData *vlist = nullptr;
    double mass = 0, tidaldamp = 0;
    Vector cg, cpos, pmi, arot;
    bool bOrbitStabilised;
    StateVectors state;
    StateVectors *S0() { return &state; }
    StateVectors *S1() { return &state; }
    void ResetSize() {}
    const Vector ComponentAngAcc(const Vector &, int) const { return Vector(); }
    bool Add(Vessel *vessel1, int port1, Vessel *vessel2, int port2, bool mixmoments);
    void ResetMassAndCG();
    void CalcPMI();
    const StateVectors ComponentStateVectors(const StateVectors *s, int comp) const;
    bool GetPMI(const Vessel *vessel, Vector &vpmi);
};
#include "SuperVessel.inc"

// ---------------------------------------------------------------- PRNG, as in dynamics.cpp

static uint64_t rngstate = 0xD0C4ED5817ull;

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

static Matrix rndrot()
{
    Matrix R;
    R.Set(rndvec(3.0));
    return R;
}

// A port at a random place that looks to a random side.
static PortSpec rndport()
{
    PortSpec port;
    Matrix R = rndrot();
    port.ref = rndvec(20.0);
    port.dir = mul(R, Vector(0, 0, 1));
    port.rot = mul(R, Vector(0, 1, 0));
    return port;
}

// ---------------------------------------------------------------- JSON out

static void pd(const char *k, double x) { printf(",\"%s\":%.17g", k, x); }
static void pvec(const char *k, const Vector &v)
{
    printf(",\"%s\":[%.17g,%.17g,%.17g]", k, v.x, v.y, v.z);
}
static void pport(const char *k, const PortSpec &p)
{
    printf("\"%s\":{\"index\":0", k);
    pvec("place", p.ref);
    pvec("direction", p.dir);
    pvec("up", p.rot);
    printf("}");
}
static void ppoint(const char *k, const AttachmentSpec &p)
{
    pport(k, PortSpec{p.ref, p.dir, p.rot});
}
static void paxes(const Matrix &R)
{
    pvec("x", mul(R, Vector(1, 0, 0)));
    pvec("y", mul(R, Vector(0, 1, 0)));
    pvec("z", mul(R, Vector(0, 0, 1)));
}

static Vessel ship()
{
    Vessel v;
    v.mass = pow(10.0, rndr(3.0, 5.5));
    // No number may be larger than the sum of the others: a body with such an inertia does
    // not exist, and the six points of the original would not be real.
    Vector a(rndr(1, 100), rndr(1, 100), rndr(1, 60));
    v.pmi = Vector(a.y + a.z, a.x + a.z, a.x + a.y);
    v.tidaldamp = rndr(0, 50);
    v.ports = {rndport(), rndport()};
    v.state.SetAngVel(rndvec(0.05));
    return v;
}

int main()
{
    printf("{\n\"mated\":[\n");
    for (int i = 0; i < 40; i++) {
        Vessel own = ship(), other = ship();
        own.dock[0] = &own.ports[0];
        other.dock[0] = &other.ports[0];
        Vector P;
        Matrix R;
        own.RelDockingPos(&other, 0, 0, P, R);
        printf("%s{", i ? ",\n" : "");
        pport("own", own.ports[0]);
        printf(",");
        pport("other", other.ports[0]);
        pvec("place", P);
        paxes(R);
        printf("}");
    }

    printf("],\n\"composites\":[\n");
    for (int i = 0; i < 30; i++) {
        int count = 2 + i % 4;
        std::vector<Vessel> ships;
        for (int k = 0; k < count; k++) ships.push_back(ship());
        for (Vessel &v : ships)
            for (int k = 0; k < 2; k++) v.dock[k] = &v.ports[k];

        // A chain: the second port of each ship holds the first port of the next one.
        SuperVessel all;
        all.vlist = new SubVesselData[all.nv = 1];
        all.vlist[0].vessel = &ships[0];
        all.vlist[0].rrot.Set(1, 0, 0, 0, 1, 0, 0, 0, 1);
        all.vlist[0].rq.Set(all.vlist[0].rrot);
        double mass = 0;
        Vector momentum;
        for (Vessel &v : ships) {
            v.state.SetVel(rndvec(2.0));
            momentum += v.state.Vel() * v.mass;
            mass += v.mass;
        }
        all.state.SetVel(momentum / mass);
        for (int k = 1; k < count; k++)
            all.Add(&ships[k - 1], 1, &ships[k], 0, k == count - 1);

        printf("%s{\"ships\":[", i ? ",\n" : "");
        for (int k = 0; k < count; k++) {
            const Vessel &v = ships[k];
            printf("%s{\"mass\":%.17g", k ? ",\n" : "", v.mass);
            pd("damping", v.tidaldamp);
            pvec("inertia", v.pmi);
            printf(",");
            pport("first", v.ports[0]);
            printf(",");
            pport("second", v.ports[1]);
            pvec("spin", v.state.AngVel());
            pvec("velocity", v.state.Vel());
            // After docking.
            pvec("place", all.vlist[k].rpos);
            paxes(all.vlist[k].rrot);
            StateVectors s = all.ComponentStateVectors(all.S1(), k);
            pvec("new_velocity", s.Vel());
            pvec("new_spin", s.AngVel());
            Vector pmi;
            all.GetPMI(&v, pmi);
            pvec("pmi", pmi);
            printf("}");
        }
        printf("]");
        pd("mass", all.mass);
        pd("damping", all.tidaldamp);
        pvec("center", all.cg);
        pvec("inertia", all.pmi);
        pvec("spin", all.state.AngVel());
        printf("}");
    }

    printf("],\n\"attached\":[\n");
    for (int i = 0; i < 40; i++) {
        Vessel parent = ship(), child = ship();
        parent.state.SetPos(rndvec(1e3)), parent.state.SetVel(rndvec(2.0));
        parent.state.SetRot(rndrot()), child.state.SetRot(rndrot());
        PortSpec p[3] = {rndport(), rndport(), rndport()};
        bool loose = i % 2;
        AttachmentSpec hold = {p[0].ref, p[0].dir, p[0].rot, false, loose, &child, nullptr};
        AttachmentSpec hook = {p[1].ref, p[1].dir, p[1].rot, true, false, &parent, &hold};
        hold.mate_attach = &hook;

        printf("%s{\"loose\":%s,", i ? ",\n" : "", loose ? "true" : "false");
        ppoint("hold", hold);
        printf(",");
        ppoint("hook", hook);
        pvec("position", parent.state.Pos());
        pvec("velocity", parent.state.Vel());
        pvec("spin", parent.state.AngVel());
        printf(",\"parent\":{\"index\":0");
        paxes(parent.state.RotM());
        printf("},\"child\":{\"index\":0");
        paxes(child.state.RotM());

        // Caught, and then moved by an arm.
        child.InitAttachmentToParent(&hook);
        printf("},\"caught\":{\"index\":0");
        pvec("place", child.attach_rpos);
        paxes(child.attach_rrot);
        parent.SetAttachmentParams(&hold, p[2].ref, p[2].dir, p[2].rot);
        printf("},");
        ppoint("moved_hold", hold);
        printf(",\"moved\":{\"index\":0");
        pvec("place", child.attach_rpos);
        paxes(child.attach_rrot);

        // Let go.
        double push = i % 4 < 2 ? 0 : rndr(0, 1);
        child.DetachFromParent(push);
        printf("},\"push\":%.17g,\"released\":{\"index\":0", push);
        pvec("position", child.state.Pos());
        pvec("velocity", child.state.Vel());
        pvec("spin", child.state.AngVel());
        paxes(child.state.RotM());
        printf("}}");
    }
    printf("]}\n");
    return 0;
}
