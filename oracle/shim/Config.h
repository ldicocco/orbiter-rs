// Shim standing in for Src/Orbiter/Config.h: Element.cpp's file-based
// constructor calls GetItemReal, which the oracle never exercises.
#ifndef __ORACLE_CONFIG_H
#define __ORACLE_CONFIG_H

#include <istream>

inline bool GetItemReal(std::istream &, const char *, double &) { return false; }

#endif // !__ORACLE_CONFIG_H
