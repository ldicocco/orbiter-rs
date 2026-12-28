// Shim standing in for Src/Orbiter/Celbody.h, so that UpdatePrecession and UpdateRotation,
// which the Makefile cuts out of the REAL Celbody.cpp, can be compiled unmodified. It has
// the members that these functions use. `Begin` holds the lines of the constructor and of
// Setup that prepare them, copied verbatim.
#ifndef __ORACLE_CELBODY_H
#define __ORACLE_CELBODY_H

#include "OrbiterAPI.h"
#include "Vecmat.h"
#include "Orbiter.h"

extern TimeData td;

struct CelestialBody {
    double rot_T, Dphi, eps_rel, Lrel0, mjd_rel, prec_T, eps_ref, lan_ref;   // from the file
    double prec_omega, rot_omega, cos_eps, sin_eps;
    double Lrel, eps_ecl, lan_ecl, rotation_off, rotation;
    Matrix R_ref, R_ecl;
    Vector R_axis;
    struct Rotation { Matrix R; void SetRot (const Matrix &r) { R = r; } } sv;
    Rotation *S1 () { return &sv; }

    void Begin (double mjd0, double epoch)
    {
        if (eps_ref) { // precession reference tilted against ecliptic normal
            double sine = sin(eps_ref), cose = cos(eps_ref);
            double sinl = sin(lan_ref), cosl = cos(lan_ref);
            R_ref.Set (1,0,0,  0,cose,-sine,  0,sine,cose);
            R_ref.premul (Matrix (cosl,0,-sinl,  0,1,0,  sinl,0,cosl));
        } else {
            R_ref = IMatrix();
        }
        prec_omega = (prec_T ? Pi2/prec_T : 0.0);
        rot_omega = Pi2/rot_T;
        cos_eps = cos(eps_rel), sin_eps = sin(eps_rel);
        Dphi += (mjd0 - epoch) * (86400.0/rot_T)*Pi2; // merge rotation at t=0 into offset
        Dphi += Lrel0*cos(eps_rel); // merge precession state into offset
        Dphi = fmod (Dphi, Pi2);
    }

    // --- implemented by the REAL Celbody.cpp ---
    void UpdatePrecession ();
    void UpdateRotation ();
};

#endif // !__ORACLE_CELBODY_H
