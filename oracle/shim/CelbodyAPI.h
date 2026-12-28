// Shim standing in for Orbitersdk/include/CelBodyAPI.h so the REAL
// atmosphere modules (EarthAtmJ71G.cpp, MarsAtm2006.cpp, VenusAtm2006.cpp)
// can be compiled unmodified. The ATMOSPHERE base class is copied verbatim
// (doc comments stripped); CELBODY2 is reduced to the two methods the
// atmosphere modules call.
#ifndef __CELBODYAPI_H
#define __CELBODYAPI_H

#include "OrbiterAPI.h"

class CELBODY2;

class ATMOSPHERE {
public:
	ATMOSPHERE (CELBODY2 *body) { cbody = body; }

	virtual const char *clbkName() const = 0;

	enum PRM_IN_FLAG {
		PRM_ALT=0x0001,
		PRM_LNG=0x0002,
		PRM_LAT=0x0004,
		PRM_FBR=0x0008,
		PRM_F  =0x0010,
		PRM_AP =0x0020
	};

	struct PRM_IN {
		double alt;
		double lng;
		double lat;
		double f107bar;
		double f107;
		double ap;
		DWORD  flag;
	};

	struct PRM_OUT {
		double T;
		double p;
		double rho;
	};

	virtual bool clbkConstants (ATMCONST *atmc) const
	{
		atmc->R = 286.91;
		atmc->gamma = 1.4;
		return false;
	}

	virtual bool clbkParams (const PRM_IN *prm_in, PRM_OUT *prm_out)
	{ return false; }

protected:
	CELBODY2 *cbody;
};

// Ephemeris data flags (copied verbatim from CelbodyAPI.h)
#define EPHEM_TRUEPOS     0x01
#define EPHEM_TRUEVEL     0x02
#define EPHEM_BARYPOS     0x04
#define EPHEM_BARYVEL     0x08
#define EPHEM_BARYISTRUE  0x10
#define EPHEM_PARENTBARY  0x20
#define EPHEM_POLAR       0x40

// Used for ephemeris interpolation (copied verbatim from CelbodyAPI.h) --
// the Galsat/Satsat module wrappers keep their interpolation samples in it
struct Sample {
	double t;
	double rad;
	double param[6];
};

// minimal celestial-body stand-in; the harness controls the rotation period.
// The OBJHANDLE constructor is what GALOBJ/SATOBJ pass through.
class CELBODY2 {
public:
	CELBODY2 () {}
	CELBODY2 (OBJHANDLE hObj) {}
	virtual ~CELBODY2 () {}
	virtual bool bEphemeris () const { return false; }
	virtual void clbkInit (FILEHANDLE cfg) {}
	OBJHANDLE GetHandle () { return (OBJHANDLE)this; }
	double SidRotPeriod () const { return sidrot_period; }
	double sidrot_period = 86164.10132;
};

#endif // !__CELBODYAPI_H
