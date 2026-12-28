// Shim standing in for Orbitersdk/include/OrbiterAPI.h, which is not
// portable (it includes <windows.h>). Astro.h only needs these constants;
// values are copied verbatim from the original header.
#ifndef __ORBITERAPI_H
#define __ORBITERAPI_H

const double PI    = 3.14159265358979323846;
const double PI05  = 1.57079632679489661923;
const double PI2   = 6.28318530717958647693;
const double RAD   = PI / 180.0;
const double DEG   = 180.0 / PI;
const double C0    = 299792458.0;
const double TAUA  = 499.004783806;
const double AU    = C0 * TAUA;

#include <math.h>

// Normalise angle to range -pi <= a < pi (copied verbatim from OrbiterAPI.h)
inline double normangle (double angle)
{
	double a = fmod (angle, PI2);
	return (a >= PI ? a-PI2 : a < -PI ? a+PI2 : a);
}

// Normalise angle to range 0 <= a < 2pi (copied verbatim from OrbiterAPI.h)
inline double posangle (double angle)
{
	double a = fmod (angle, PI2);
	return (a >= 0.0 ? a : a+PI2);
}

// Log stubs for ELP82.cpp (the oracle has no log file)
inline void oapiWriteLogError (const char *, ...) {}
inline void oapiWriteLogV (const char *, ...) {}

// --- additions for the atmosphere modules (EarthAtmJ71G etc.) ---

typedef unsigned long DWORD;
typedef void *OBJHANDLE;
typedef void *HINSTANCE;
typedef void *FILEHANDLE;
inline bool oapiReadItem_float (FILEHANDLE, char *, double &) { return false; }
#define DLLCLBK inline
#define DLLEXPORT

// --- additions for the moon-theory modules (Galsat.cpp, Satsat.cpp) ---
// The module wrappers convert simulation time to MJD through this call; the
// harness sets the session reference date (inline function with a static
// local, so every translation unit shares the one instance).
inline double &oracleMJDref () { static double mjd_ref = 51544.5; return mjd_ref; }
inline double oapiTime2MJD (double t) { return oracleMJDref() + t/86400.0; }

typedef union {
	double data[3];
	struct { double x, y, z; };
} VECTOR3;

inline VECTOR3 operator- (const VECTOR3 &a)
{ VECTOR3 v; v.x = -a.x; v.y = -a.y; v.z = -a.z; return v; }

// ATMCONST copied verbatim from OrbiterAPI.h (doc comments stripped)
typedef struct {
	double p0;
	double rho0;
	double R;
	double gamma;
	double C;
	double O2pp;
	double altlimit;
	double radlimit;
	double horizonalt;
	VECTOR3 color0;
} ATMCONST;

// oracle-controlled simulation state behind the oapi query functions the
// atmosphere modules call (set by the dynamics.cpp harness)
extern double oracle_mjd;
extern double oracle_slng, oracle_slat;

inline double oapiGetSimMJD () { return oracle_mjd; }
inline void oapiGetGlobalPos (OBJHANDLE, VECTOR3 *p) { p->x = p->y = p->z = 0.0; }
inline void oapiGlobalToEqu (OBJHANDLE, const VECTOR3&, double *lng, double *lat, double *rad)
{ *lng = oracle_slng; *lat = oracle_slat; *rad = 1.0; }

#endif // !__ORBITERAPI_H
