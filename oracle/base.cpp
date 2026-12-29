// Golden-vector generator for the objects of surface bases.
//
// Baseobj.cpp is compiled as a whole, without its #include lines: it needs only names of
// Direct3D and small pieces of the program, which stand here instead. Whatever draws does
// nothing. The objects are read from text, as in the file of a base.

#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <math.h>
#include <iostream>
#include <sstream>
#include <algorithm>
#include <cmath>
#include "Vecmat.h"
#include "OrbiterAPI.h"
using namespace std;

// Baseobj.cpp reads such numbers with scanf and "%d": they must have 32 bits.
#define DWORD uint32_t
#define TRACENEW
#define LOGOUT(...)
#define LOGOUT_ERR(...)
#define _stricmp strcasecmp
#define _strnicmp strncasecmp
#define _strdup strdup
#define D3DVAL(x) ((float)(x))
#define D3DRGBA(r, g, b, a) 0
typedef uint16_t WORD;
typedef int BOOL;
typedef void VOID;
typedef void *LPVOID;
typedef long long LONGLONG;
typedef float D3DVALUE;
typedef uint32_t D3DCOLOR;
typedef void *SURFHANDLE, *LPDIRECTDRAWSURFACE7;
struct D3DVECTOR { float x, y, z; };
struct VECTOR2D { float x, y; };
struct D3DMATERIAL7 { struct { float r, g, b, a; } diffuse, ambient, specular, emissive; float power; };
struct NTVERTEX { float x, y, z, nx, ny, nz, tu, tv; };
struct POSTEXVERTEX { float x, y, z, tu, tv; };
struct VERTEX_XYZ { float x, y, z; };
enum { TRUE = 1, FALSE = 0, D3DPT_TRIANGLELIST, D3DPT_TRIANGLESTRIP, D3DPT_TRIANGLEFAN, D3DFVF_VERTEX, D3DFVF_XYZ,
       D3DRENDERSTATE_ALPHABLENDENABLE, D3DRENDERSTATE_AMBIENT, D3DRENDERSTATE_LIGHTING,
       D3DRENDERSTATE_DESTBLEND, D3DRENDERSTATE_SRCBLEND, D3DRENDERSTATE_ZBIAS, D3DRENDERSTATE_ZENABLE,
       D3DRENDERSTATE_ZWRITEENABLE, D3DRENDERSTATE_CULLMODE, D3DCULL_NONE, D3DCULL_CCW, D3DRENDERSTATE_TEXTUREFACTOR,
       D3DTSS_COLOROP, D3DTSS_COLORARG1, D3DTSS_COLORARG2, D3DTOP_SELECTARG1, D3DTOP_SELECTARG2, D3DTOP_MODULATE,
       D3DTA_TFACTOR, D3DTA_TEXTURE, D3DTA_DIFFUSE, D3DTSS_ALPHAOP, D3DTSS_ALPHAARG1, D3DTSS_ALPHAARG2,
       D3DBLEND_ONE, D3DBLEND_ZERO, D3DBLEND_SRCALPHA, D3DBLEND_INVSRCALPHA, POSTEXVERTEXFLAG };
struct IDirect3DDevice7 {
    template <class... A> int SetRenderState(A...) { return 0; }
    template <class... A> int GetRenderState(A...) { return 0; }
    template <class... A> int SetTexture(A...) { return 0; }
    template <class... A> int SetTextureStageState(A...) { return 0; }
    template <class... A> int SetMaterial(A...) { return 0; }
    template <class... A> int GetMaterial(A...) { return 0; }
    template <class... A> int DrawPrimitive(A...) { return 0; }
    template <class... A> int DrawIndexedPrimitive(A...) { return 0; }
    template <class... A> int SetTransform(A...) { return 0; }
};
typedef IDirect3DDevice7 *LPDIRECT3DDEVICE7;

static LONGLONG NameToId(const char *name)
{
    LONGLONG id = 0;
    char *cid = (char *)&id;
    int i = 0;
    for (const char *c = name; *c; c++, i++) cid[i % 8] += toupper(*c);
    return id;
}

static char *trim_string(char *s)
{
    if (char *c = strchr(s, ';')) *c = 0;
    while (*s == ' ' || *s == '\t') s++;
    for (char *c = s + strlen(s); c > s && (c[-1] == ' ' || c[-1] == '\t' || c[-1] == '\r');) *--c = 0;
    return s;
}

struct TimeData { double SimT0, SimT1, SimDT; } td;

// The land is invented. The Rust tests build the same one.
static double steep = 0;
struct Planet {
    double size;
    double Size() const { return size; }
    double Elevation(double lng, double lat) const { return steep * sin(4000 * lng) * cos(3000 * lat); }
};
class Base {
public:
    double lng, lat;
    bool sphere;
    Planet planet;
    Vector sun;
    const Planet *RefPlanet() const { return &planet; }
    double Elevation() const { return planet.Elevation(lng, lat); }
    bool MapObjectsToSphere() const { return sphere; }
    const char *Name() const { return ""; }
    void Rel_EquPos(const Vector &relpos, double &_lng, double &_lat) const
    {
        _lng = lng + relpos.z / (planet.Size() * cos(lat));
        _lat = lat - relpos.x / planet.Size();
    }
    bool GetGenericTexture(LONGLONG, SURFHANDLE &, SURFHANDLE &) const { return false; }
    const Vector *SunDirectionBuffered() const { return &sun; }
    Vector4 ShadowColor() const { return Vector4(); }
    Matrix GRot() const { return IMatrix(); }
    Vector GPos() const { return Vector(); }
};
struct Camera {
    Vector pos, dir;
    double Aperture() const { return 0.4; }
    Vector GPos() const { return pos; }
    Vector Direction() const { return dir; }
};
static Camera camera;
struct Settings { struct { bool bShadows; } CfgVisualPrm; } settings = {{false}};
struct Orbiter { Settings *Cfg() { return &settings; } };
struct GroupSpec { NTVERTEX *Vtx; WORD *Idx; DWORD nVtx, nIdx, UsrFlag; };
class Mesh {
public:
    enum { ROTATE_Y };
    template <class... A> Mesh(A...) {}
    DWORD nGroup() { return 0; }
    GroupSpec *GetGroup(int) { return 0; }
    template <class... A> void Scale(A...) {}
    template <class... A> void Rotate(A...) {}
    template <class... A> void Translate(A...) {}
    template <class... A> void Render(A...) {}
    template <class... A> void RenderGroup(A...) {}
};
static bool LoadMesh(const char *, Mesh &) { return false; }
static void Find2DConvexHull(DWORD, VECTOR2D *, DWORD *, WORD **) {}

#define private public
#define protected public
#include "Baseobj.h.inc"
#include "Baseobj.cpp.inc"
#undef private
#undef protected

Orbiter *g_pOrbiter = new Orbiter;
Camera *g_camera = &camera;
char DBG_MSG[256];

static const char *objects[] = {
    "BLOCK\nPOS 120 3 -80\nSCALE 40 15 30\nROT 30\nTEX1 a 2 3\nTEX2 b 1.5 1\nTEX3 c 4 5\nEND\n",
    "BLOCK\nPOS -2500 0 900\nSCALE 7\nEND\n",
    "HANGAR\nPOS 300 0 200\nSCALE 60 25 90\nROT -70\nTEX1 a 2 3\nTEX2 b 1.5 1\nTEX3 c 4 5\nEND\n",
    "HANGAR2\nPOS 300 0 200\nSCALE 60 25 90\nROT 110\nTEX1 a 2 3\nTEX2 b 1.5 1\nTEX3 c 4 5\nEND\n",
    "HANGAR2\nPOS 30 1 -200\nSCALE 20 9 40\nROOFH 2\nTEX1 a 1 1\nEND\n",
    "HANGAR3\nPOS 10 0 20\nSCALE 50 20 80\nROT 45\nTEX3 c 4 5\nEND\n",
    "TANK\nPOS 0 -15 700\nSCALE 30 40 25\nROT 15\nNSTEP 24\nTEX1 a 8 2\nTEX2 b 1 1\nEND\n",
    "TANK\nPOS 0 0 0\nSCALE 3 4 3\nEND\n",
    "LPAD1\nPOS -500 0 700\nSCALE 1.5\nROT 20\nTEX a\nNAV 132.1\nEND\n",
    "LPAD2\nPOS 700 0 -300\nROT 80\nTEX a\nEND\n",
    "LPAD2A\nPOS 700 0 -300\nROT -80\nSCALE 2\nTEX a\nEND\n",
    "LPAD2A\nPOS 900 0 -300\nTEX a\nEND\n",
    "RUNWAY\nEND1 -1200 0 400\nEND2 1500 0 -900\nWIDTH 60\nILS1 110.1\nRWTEX a\nNRWSEG 3\n"
    "RWSEG1 1 0.1 0.25 0.5 1 0.875\nRWSEG2 4 0.8 0 0.25 1 0.5\nRWSEG3 1 0.1 0.25 0.5 0.875 1\nEND\n",
    "RUNWAY\nEND1 -1200 0 400\nEND2 1500 0 -900\nNRWSEG 1\nEND\n",
};

static void number(double x, bool first) { printf("%s%.9g", first ? "" : ",", x); }

static void group(const NTVERTEX *vtx, DWORD nvtx, const WORD *idx, DWORD nidx, bool first)
{
    printf("%s\n{\"corners\":[", first ? "" : ",");
    for (DWORD i = 0; i < nvtx; i++) {
        const float *f = &vtx[i].x;
        printf(i ? ",[" : "[");
        for (int j = 0; j < 8; j++) number(f[j], !j);
        printf("]");
    }
    printf("],\"triangles\":[");
    for (DWORD i = 0; i < nidx; i += 3) printf("%s[%d,%d,%d]", i ? "," : "", idx[i], idx[i + 1], idx[i + 2]);
    printf("]}");
}

static Base make(int i)
{
    Base base;
    base.lng = 0.5 + i, base.lat = 0.7 - 0.05 * i;
    base.sphere = i % 2;
    base.planet.size = 1.738e6;
    return base;
}

static void head(const char *text, const Base &base, bool first)
{
    printf("%s\n{\"text\":\"", first ? "" : ",");
    for (const char *c = text; *c; c++) *c == '\n' ? printf("\\n") : printf("%c", *c);
    printf("\",\"location\":[%.17g,%.17g],\"radius\":%.17g,\"steep\":%.17g,\"sphere\":%s", base.lng * DEG,
           base.lat * DEG, base.planet.size, steep, base.sphere ? "true" : "false");
}

static BaseObject *build(const char *text, const Base &base)
{
    istringstream is(text);
    BaseObject *object = BaseObject::Create(&base, is);
    if (Lpad *pad = dynamic_cast<Lpad *>(object)) pad->padno = 36;
    object->Setup();
    object->Activate();
    return object;
}

static void section_objects()
{
    printf("\"objects\":[");
    for (size_t i = 0; i < sizeof(objects) / sizeof(*objects); i++) {
        steep = 40;
        Base base = make(i);
        BaseObject *object = build(objects[i], base);
        head(objects[i], base, !i);
        printf(",\"groups\":[");
        for (int j = 0; j < object->nGroup(); j++) {
            DWORD nvtx, nidx, ofs = 0;
            LONGLONG id;
            bool under, ground;
            object->GetGroupSpec(j, nvtx, nidx, id, under, ground);
            // One group of the original writes more numbers than it has.
            NTVERTEX *vtx = new NTVERTEX[nvtx + 64];
            WORD *idx = new WORD[nidx + 64];
            object->ExportGroup(j, vtx, idx, ofs);
            group(vtx, nvtx, idx, nidx, !j);
        }
        printf("]}");
    }
    printf("]");
}

static const char *trains[] = {
    "TRAIN1\nEND1 -77 0 -45\nEND2 -600 60 -390\nMAXSPEED 25\nSLOWZONE 150\nTEX a 40\nEND\n",
    "TRAIN2\nEND1 -77 0 -45\nEND2 -1169 0 -675\nHEIGHT 12\nMAXSPEED 50\nSLOWZONE 200\nTEX a 100\nEND\n",
};

static void section_trains()
{
    printf("\"trains\":[");
    for (int i = 0; i < 2; i++) {
        steep = 0;
        Base base = make(2 * i);
        srand(1);
        Train *train = (Train *)build(trains[i], base);
        head(trains[i], base, !i);
        printf(",\"groups\":[");
        DWORD ofs = 0;
        NTVERTEX vtx[2][64];
        WORD idx[2][128];
        for (int j = 0; j < 2; j++) {
            train->ExportGroup(j, vtx[j], idx[j], ofs);
            group(vtx[j], j == 1 && !i ? 8 : 30, idx[j], j == 1 && !i ? 18 : 78, !j);
        }
        if (Train2 *hanging = dynamic_cast<Train2 *>(train)) {
            // What the original draws as strips of triangles becomes triangles.
            const NTVERTEX *rail = hanging->dyndata->rail;
            int spans = hanging->dyndata->ng, n = (spans + 1) * 12 + spans * 8, k = 0;
            WORD *list = new WORD[n * 3];
            for (int v = 0; v < n;) {
                int length = v < (spans + 1) * 12 ? 6 : 4;
                for (int t = 0; t + 2 < length; t++) {
                    list[k++] = v + t, list[k++] = v + t + 1 + t % 2, list[k++] = v + t + 2 - t % 2;
                }
                v += length;
            }
            group(rail, n, list, k, false);
        }
        printf("],\"length\":%.9g,\"way\":[", train->length);
        td.SimDT = 0.002;
        float pos = train->minpos, vel = 1;
        for (int step = 0; step <= 60000; step++) {
            if (step % 5000 == 0) printf("%s[%.9g,%.9g]", step ? "," : "", step * td.SimDT, pos);
            bool stop;
            train->MoveCabin(pos, vel, stop);
        }
        printf("]}");
    }
    printf("]");
}

static void section_panels()
{
    const char *text = "SOLARPLANT\nPOS 100 0 50\nSCALE 1.5\nSPACING 30 50\nGRID 2 3\nROT 25\nTEX a\nEND\n";
    printf("\"panels\":[");
    Vector suns[] = {Vector(0.6, 0.64, -0.48), Vector(-0.8, 0.6, 0), Vector(0.36, -0.8, 0.48)};
    for (int i = 0; i < 3; i++) {
        steep = 0;
        Base base = make(0);
        base.sun = suns[i];
        SolarPlant *plant = (SolarPlant *)build(text, base);
        td.SimT1 = 0;
        plant->Update();
        head(text, base, !i);
        printf(",\"sun\":[%.17g,%.17g,%.17g],\"groups\":[", suns[i].x, suns[i].y, suns[i].z);
        group(plant->Vtx, plant->nVtx, plant->Idx, plant->nIdx, true);
        printf("]}");
    }
    printf("]");
}

static void section_lights()
{
    const char *text = "RUNWAYLIGHTS\nEND1 -1150 0 -2880\nEND2 -5600 0 -5435\nWIDTH 100\nCOUNT1 12\n"
                       "PAPI 20 3 -2000\nVASI 1.5 152 671\nEND\n";
    printf("\"lights\":[");
    Vector eyes[] = {Vector(9000, 3000, 3000), Vector(9000, 4900, 3000), Vector(-9000, 300, -8000),
                     Vector(-14000, 4300, -10300), Vector(-15000, 3300, -10300)};
    for (int i = 0; i < 5; i++) {
        steep = 0;
        Base base = make(0);
        base.sun = Vector(0.5, i % 2 ? 0.5 : 0.1, 0);
        td.SimT0 = 0;
        RunwayLights *lights = (RunwayLights *)build(text, base);
        lights->dyndata->csun = &base.sun.y;
        camera.pos = eyes[i];
        camera.dir = Vector(i < 2 ? -1 : 1, 0, 0);
        for (int step = 0; step <= 4 * i; step++) {
            td.SimT1 = 0.1001 * (step + 1);
            lights->Update();
        }
        RunwayLights::DYNDATA *d = lights->dyndata;
        head(text, base, !i);
        printf(",\"eye\":[%.17g,%.17g,%.17g],\"look\":[%.17g,0,0],\"sun\":%.17g,\"time\":%.17g,\"whites\":%d,\"lamps\":[",
               eyes[i].x, eyes[i].y, eyes[i].z, camera.dir.x, base.sun.y, td.SimT1, d->PAPIwhite);
        // The middle of the four corners of every lamp, and whether it is red.
        int night = d->nVtx_white_night / 4, white = night + d->nVtx_white_day / 4, red = white + d->nVtx_red / 4;
        bool first = true;
        for (int k = d->night ? 0 : night; k < red; k++) {
            const POSTEXVERTEX *v = d->Vtx + 4 * k;
            if (k == red - 1) continue; // the red bar is a rectangle
            printf("%s[%.9g,%.9g,%d]", first ? "" : ",", (v[0].x + v[2].x) / 2, (v[0].z + v[2].z) / 2, k >= white);
            first = false;
        }
        for (int k = 0; k < 8; k++) {
            const POSTEXVERTEX *v = d->Vtx_PAPI + 4 * k;
            printf(",[%.9g,%.9g,%d]", (v[0].x + v[2].x) / 2, (v[0].z + v[2].z) / 2, k % 4 < 4 - d->PAPIwhite);
        }
        printf("]}");
    }
    printf("]");
}

int main()
{
    printf("{");
    section_objects(), printf(",\n");
    section_trains(), printf(",\n");
    section_panels(), printf(",\n");
    section_lights();
    printf("}\n");
    return 0;
}
