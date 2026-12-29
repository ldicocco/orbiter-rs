// Golden-vector generator for ships that hit each other.
//
// CollisionCore.cpp stands on its own and is compiled as it is. The impulse is a part of the
// long function Vessel::ResolveCollisionWith, and the Makefile cuts it out of the middle,
// unchanged: from the velocities of the contact point to the changes of both ships.

#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
#include <algorithm>
#include <vector>
#include "Vecmat.h"
#include "CollisionCore.h"

using std::max;
using std::min;

// xorshift64*, as in the other generators.
static uint64_t seed = 0x9e3779b97f4a7c15ull;
static double rnd()
{
    seed ^= seed >> 12, seed ^= seed << 25, seed ^= seed >> 27;
    return (double)((seed * 2685821657736338717ull) >> 11) / 9007199254740992.0;
}
static double rndr(double lo, double hi) { return lo + (hi - lo) * rnd(); }
static Vector rndvec(double scale)
{
    double x = rndr(-scale, scale), y = rndr(-scale, scale), z = rndr(-scale, scale);
    return Vector(x, y, z);
}
static void pd(const char *k, double x) { printf(",\"%s\":%.17g", k, x); }
static void pvec(const char *k, const Vector &v)
{
    printf(",\"%s\":[%.17g,%.17g,%.17g]", k, v.x, v.y, v.z);
}

typedef std::vector<VECTOR3> Cloud;

static void add(Cloud &cloud, const Vector &p)
{
    VECTOR3 v;
    v.x = p.x, v.y = p.y, v.z = p.z;
    cloud.push_back(v);
}

static Matrix turned()
{
    Vector axis(rndvec(1).unit());
    double angle = rndr(0, 3);
    Quaternion q;
    Vector s = axis * sin(angle / 2);
    q.Set(s.x, s.y, s.z, cos(angle / 2));
    Matrix m;
    m.Set(q);
    return m;
}

// A box, a cloud of points or a triangle, about a place.
static Cloud shape(int kind, const Vector &place, bool straight)
{
    Cloud cloud;
    Matrix m;
    if (straight) m.Set(1, 0, 0, 0, 1, 0, 0, 0, 1);
    else m = turned();
    Vector half(rndr(0.5, 3), rndr(0.5, 3), rndr(0.5, 3));
    if (straight) half.Set(floor(half.x + 1), floor(half.y + 1), floor(half.z + 1));
    if (kind == 0)
        for (int i = 0; i < 8; i++)
            add(cloud, place + mul(m, Vector(i & 1 ? half.x : -half.x, i & 2 ? half.y : -half.y,
                                             i & 4 ? half.z : -half.z)));
    else
        for (int i = 0; i < (kind == 1 ? 20 : 3); i++) add(cloud, place + rndvec(2.5));
    return cloud;
}

static void pcloud(const char *k, const Cloud &cloud)
{
    printf(",\"%s\":[", k);
    for (size_t i = 0; i < cloud.size(); i++)
        printf("%s[%.17g,%.17g,%.17g]", i ? "," : "", cloud[i].x, cloud[i].y, cloud[i].z);
    printf("]");
}

static void section_hulls()
{
    printf("\"hulls\":[");
    for (int i = 0; i < 80; i++) {
        bool straight = i % 8 == 7;
        Vector away = rndvec(3.5);
        if (straight) away.Set(floor(away.x), floor(away.y), floor(away.z));
        Cloud a = shape(i % 2, Vector(0, 0, 0), straight);
        Cloud b = shape(i % 3, away, straight);
        double margin = i % 5 == 4 ? 0.25 : 0;
        CollisionCore::Simplex simplex;
        bool hit = CollisionCore::Intersect(a.data(), a.size(), b.data(), b.size(), simplex, margin);
        printf("%s\n{\"hit\":%s", i ? "," : "", hit ? "true" : "false");
        pd("margin", margin), pcloud("a", a), pcloud("b", b);
        Vector normal, place;
        double depth;
        if (hit && margin == 0 &&
            CollisionCore::Penetration(a.data(), a.size(), b.data(), b.size(), simplex, normal, depth, place))
            pvec("normal", normal), pd("depth", depth), pvec("place", place);
        printf("}");
    }
    printf("]");
}

// What the piece of ResolveCollisionWith needs.
struct Root {
    bool destroyed = false;
    void RequestDestruct() { destroyed = true; }
};
static struct { double SimDT; } td;

static void section_impulse()
{
    printf(",\n\"impulse\":[");
    for (int i = 0; i < 60; i++) {
        StateVectors stateA, stateB, *sA = &stateA, *sB = &stateB;
        Vector pmiA(rndr(1, 30), rndr(1, 30), rndr(1, 30)), pmiB(rndr(1, 30), rndr(1, 30), rndr(1, 30));
        double massA = pow(10.0, rndr(2, 5.5)), massB = pow(10.0, rndr(2, 5.5));
        struct { double depth; } bestRes = {rndr(0, 2)};
        td.SimDT = rndr(0.005, 0.2);
        Vector normGlobal = rndvec(1).unit();
        double speed = pow(10.0, rndr(-2, 2));
        stateA.SetRot(turned()), stateB.SetRot(turned());
        stateA.SetPos(Vector(0, 0, 0)), stateB.SetPos(normGlobal * -rndr(4, 12) + rndvec(2));
        stateA.SetVel(normGlobal * -speed + rndvec(speed)), stateB.SetVel(rndvec(0.1 * speed));
        stateA.SetAngVel(rndvec(0.2)), stateB.SetAngVel(rndvec(0.2));
        Vector rA = normGlobal * -rndr(2, 6) + rndvec(2), rB = rA - stateB.Pos();
        Root roots[2], *my_root = roots, *v_root = roots + 1;

        printf("%s\n{\"step\":%.17g", i ? "," : "", td.SimDT);
        pd("depth", bestRes.depth), pvec("normal", normGlobal), pvec("place", rA);
        for (int j = 0; j < 2; j++) {
            const StateVectors *s = j ? sB : sA;
            printf(",\"%s\":{\"mass\":%.17g", j ? "b" : "a", j ? massB : massA);
            pvec("pmi", j ? pmiB : pmiA), pvec("position", s->Pos()), pvec("velocity", s->Vel());
            const Matrix &r = s->RotM();
            pvec("x", Vector(r.m11, r.m21, r.m31)), pvec("y", Vector(r.m12, r.m22, r.m32));
            pvec("z", Vector(r.m13, r.m23, r.m33)), pvec("spin", s->AngVel()), printf("}");
        }
        auto resolve = [&]() {
#include "Impulse.inc"
            pvec("shiftA", deltaPosA), pvec("velA", deltaVelA), pvec("spinA", deltaOmegaA);
            pvec("shiftB", deltaPosB), pvec("velB", deltaVelB), pvec("spinB", deltaOmegaB);
        };
        resolve();
        printf("}");
    }
    printf("]");
}

int main()
{
    printf("{");
    section_hulls();
    section_impulse();
    printf("}\n");
    return 0;
}
