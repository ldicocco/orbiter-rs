// Shim standing in for Src/Orbiter/Orbiter.h (Win32 app class), providing
// just the declarations the compiled originals need: the real TimeData class
// (compiled from Src/Orbiter/TimeData.cpp) behind the `td` global, and a
// minimal Orbiter type behind `g_pOrbiter` (both defined in the oracle
// mains). Also provides fopen_s for PinesGrav.cpp (MSVC-ism).
#ifndef __ORACLE_ORBITER_H
#define __ORACLE_ORBITER_H

#include <algorithm>
#include <fstream>
#include <stdio.h>

#include "TimeData.h"

class Orbiter {
public:
    const char *ConfigPath(const char *) { return ""; }
};

#ifndef _MSC_VER
inline int fopen_s(FILE **f, const char *name, const char *mode)
{
    *f = fopen(name, mode);
    return (*f ? 0 : 1);
}
#endif

#endif // !__ORACLE_ORBITER_H
