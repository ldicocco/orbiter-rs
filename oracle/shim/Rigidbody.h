// Shim standing in for Src/Orbiter/Rigidbody.h so that the REAL
// BodyIntegrator.cpp can be compiled unmodified. It declares the RigidBody
// class with exactly the members and methods the integrator code uses.
//
// The environment callbacks (GetIntermediateMoments etc.) are implemented in
// dynamics.cpp with a controlled two-body gravity field plus the original
// gravity-gradient torque formula (copied verbatim from Rigidbody.cpp), so
// the integrators can be exercised step-for-step and their results recorded
// as golden vectors.
#ifndef __ORACLE_RIGIDBODY_H
#define __ORACLE_RIGIDBODY_H

#include "Vecmat.h"
#include "Element.h"

class CelestialBody; // opaque here; a stand-in is defined in dynamics.cpp

class RigidBody {
public:
    RigidBody ();

    // --- state accessed by BodyIntegrator.cpp ---
    StateVectors *S0 () { return &sv0; }        // current state
    StateVectors *S1 () { return &sv1; }        // update state
    const StateVectors *S0 () const { return &sv0; }
    StateVectors sv0, sv1;
    Vector acc, arot;                // linear/angular acceleration (persist across steps)
    Vector cpos, cvel;               // state relative to reference body (Encke)
    Vector acc_pert;                 // perturbation acceleration (Encke)
    Vector pmi;                      // principal moments of inertia (mass-normalised)
    double tidaldamp;                // gravity-gradient damping factor
    Elements *el;                    // osculating elements (Encke)
    const CelestialBody *cbody;      // orbit reference body (opaque)

    // oracle-controlled environment: point mass with gravitational
    // parameter mu sitting at the origin
    double mu;

    void GetIntermediateMoments (Vector &acc, Vector &tau,
        const StateVectors &state, double tfrac, double dt);
    void GetIntermediateMoments_pert (Vector &acc, Vector &tau,
        const StateVectors &state_rel, double tfrac, double dt,
        const CelestialBody *cbody);
    Vector EulerInv_full (const Vector &tau, const Vector &omega) const;
    Vector EulerInv_simple (const Vector &tau, const Vector &omega) const;

    // --- implemented by the REAL BodyIntegrator.cpp ---
    void RKdrv_LinAng (double h, int nsub, int isub, int n, const double *alpha, const double *beta, const double *gamma);
    void RK2_LinAng (double h, int nsub, int isub);
    void RK4_LinAng (double h, int nsub, int isub);
    void RK5_LinAng (double h, int nsub, int isub);
    void RK6_LinAng (double h, int nsub, int isub);
    void RK7_LinAng (double h, int nsub, int isub);
    void RK8_LinAng (double h, int nsub, int isub);
    void SY2_LinAng (double h, int nsub, int isub);
    void SY4_LinAng (double h, int nsub, int isub);
    void SY6_LinAng (double h, int nsub, int isub);
    void SY8_LinAng (double h, int nsub, int isub);
    void Encke ();
};

#endif // !__ORACLE_RIGIDBODY_H
