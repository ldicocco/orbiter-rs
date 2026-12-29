# The oracle: Orbiter's own C++ functions, compiled here to produce the golden vectors
# that the Rust code is tested against (Volume 1, Chapter 4).
#
#     make -j4          build the nine programs in build/
#     make -j4 golden   run them and rewrite ../golden/*.json
#     make -j4 check    run them and compare with ../golden/*.json, changing nothing
#
# The files in ../golden come from macOS. The sine of another system changes last digits.
#
#     math        vectors, dates, orbital elements, constants     -> math.json
#     dynamics    integrators, gravity, atmospheres, ELP2000-82   -> dynamics.json
#     ephemeris   the moons of Jupiter (Lieske) and Saturn (TASS)  -> ephemeris.json
#     planets     the planets (VSOP87), precession and rotation    -> planets.json
#     vessel      the autopilots of a ship                         -> vessel.json
#     docking     ships that are docked to each other              -> docking.json
#     flight      ships in the air and on the ground               -> flight.json
#     collision   ships that hit each other                        -> collision.json
#     base        the buildings, pads, trains and lights of bases  -> base.json
#
# The sources are the pinned ones of ../upstream (tools/upstream.py fetch). They are
# compiled as they are, except for the patches below, none of which changes a number:
#
#   Vecmat.h        a default argument on a friend declaration, which clang rejects
#   ELP82, Galsat,  Windows paths to the data files, two modules that export a function
#   Satsat, Vsop87  of the same name, and an `inline` that hides it from the harness
#   Celbody.cpp     only three functions of it, cut out: the class needs the whole program
#   Vessel.cpp,     only the autopilots, the forces of air and ground, the impulse of a
#   SuperVessel.cpp collision, and what has to do with docking, for the same reason
#   DeltaGlider.cpp, ShuttlePB.cpp    only how their wings answer to the air
#   elevmgr.cpp     only the height at a place, for a tile of invented heights
#   Baseobj.cpp     without its #include lines, with empty functions for all that draws

ORBITER ?= $(abspath ../upstream)
CORE     = $(ORBITER)/Src/Orbiter
CELBODY  = $(ORBITER)/Src/Celbody
ATM      = $(foreach m,Earth/Atmosphere/EarthAtmJ71G Earth/Atmosphere/EarthAtm2006 Mars/Atmosphere/MarsAtm2006 \
             Venus/Atmosphere/VenusAtm2006,$(CELBODY)/Vsop87/$(m))
B        = build
GOLDEN   = ../golden

CXX      ?= clang++
# -ffp-contract=off: on arm64, clang joins a*b+c into one fused operation by default. Rust
# never does, and the last digits would differ.
# algorithm, fstream: TimeData.cpp and Vsop87.cpp use them without including them. The
# modules of the moons must not see the first: with `using namespace std`, their `sample`
# collides with std::sample.
CXXFLAGS = -std=c++17 -O2 -ffp-contract=off -I$(B) -Ishim -w -DORBITER_ROOT_DIR='"$(ORBITER)"'
WITH_ALGORITHM = -include algorithm -include fstream

PROGRAMS = math dynamics ephemeris planets vessel docking flight collision base
MATH_SRC = Vecmat Astro Element TimeData
DYN_SRC  = $(MATH_SRC) PinesGrav BodyIntegrator ELP82 EarthAtmJ71G \
           EarthAtm2006 MarsAtm2006 VenusAtm2006
EPH_SRC  = Galsat Lieske Satsat Tass17
PLN_SRC  = Vecmat Astro TimeData Vsop87 Celbody
DATA     = ELP82.dat ephem_e15.dat tass17.dat
VSOP     = Sun:Vsop87E_sun Mercury:Vsop87B_mer Venus:Vsop87B_ven Earth:Vsop87B_ear \
           Mars:Vsop87B_mar Jupiter:Vsop87B_jup Saturn:Vsop87B_sat Uranus:Vsop87B_ura \
           Neptune:Vsop87B_nep

objects  = $(1:%=$(B)/%.o)

all: $(PROGRAMS:%=$(B)/%)

$(B)/math: $(B)/math.o $(call objects,$(MATH_SRC))
$(B)/dynamics: $(B)/dynamics.o $(call objects,$(DYN_SRC))
$(B)/ephemeris: $(B)/ephemeris.o $(call objects,$(EPH_SRC))
$(B)/planets: $(B)/planets.o $(call objects,$(PLN_SRC))
$(B)/vessel: $(B)/vessel.o $(B)/Vecmat.o
$(B)/docking: $(B)/docking.o $(B)/Vecmat.o
$(B)/flight: $(B)/flight.o $(B)/Vecmat.o
$(B)/collision: $(B)/collision.o $(B)/CollisionCore.o $(B)/Vecmat.o
$(B)/base: $(B)/base.o $(B)/Vecmat.o
$(PROGRAMS:%=$(B)/%):
	$(CXX) -o $@ $^

HARNESS = $(call objects,$(PROGRAMS))
COPIED  = $(call objects,$(sort $(DYN_SRC) $(EPH_SRC) $(PLN_SRC) CollisionCore))
$(call objects,ephemeris $(EPH_SRC)): WITH_ALGORITHM =
$(HARNESS): $(B)/%.o: %.cpp $(B)/sources
	$(CXX) $(CXXFLAGS) $(WITH_ALGORITHM) -c -o $@ $<
$(COPIED): $(B)/%.o: $(B)/sources
	$(CXX) $(CXXFLAGS) $(WITH_ALGORITHM) -c -o $@ $(B)/$*.cpp

# One stamp for all copies: they belong to one commit of upstream.
$(B)/sources: Makefile $(wildcard shim/*.h) $(ORBITER)/.git/HEAD
	@test -d "$(CORE)" || { echo "no sources in $(ORBITER): run tools/upstream.py fetch"; exit 1; }
	mkdir -p $(B)
	cp $(foreach f,$(MATH_SRC) PinesGrav,$(CORE)/$(f).cpp $(CORE)/$(f).h) $(CORE)/BodyIntegrator.cpp \
	    $(CORE)/CollisionCore.cpp $(CORE)/CollisionCore.h $(B)/
	sed 's/int \*sing = 0)/int *sing)/' $(CORE)/Vecmat.h > $(B)/Vecmat.h
	cp $(foreach d,$(ATM),$(wildcard $(d)/*.cpp $(d)/*.h)) $(B)/
	cp $(addprefix $(CELBODY)/,Galsat/Galsat.h Galsat/Lieske.cpp Satsat/Satsat.h Satsat/Tass17.cpp) $(B)/
	sed 's|Config\\\\Moon\\\\Data\\\\||' $(CELBODY)/Moon/ELP82.cpp > $(B)/ELP82.cpp
	sed -e 's/InitModule/GalsatInitModule/' -e 's/^DLLCLBK //' -e 's|Config\\\\Jupiter\\\\Data\\\\||g' \
	    $(CELBODY)/Galsat/Galsat.cpp > $(B)/Galsat.cpp
	sed -e 's/InitModule/SatsatInitModule/' -e 's/^DLLCLBK //' -e 's|Config\\\\Saturn\\\\Data\\\\||g' \
	    $(CELBODY)/Satsat/Satsat.cpp > $(B)/Satsat.cpp
	cp $(CELBODY)/Moon/Config/Moon/Data/ELP82.dat $(CELBODY)/Galsat/ephem_e15.dat \
	    $(CELBODY)/Satsat/tass17.dat $(B)/
	cp $(CELBODY)/Vsop87/Vsop87.h $(B)/
	sed 's|Config\\\\%s\\\\Data\\\\|Config/%s/Data/|' $(CELBODY)/Vsop87/Vsop87.cpp > $(B)/Vsop87.cpp
	(printf '#include "Celbody.h"\n'; for f in 'Pol2Crt (.*dovel)' 'CelestialBody::UpdatePrecession ()' \
	    'CelestialBody::UpdateRotation ()'; do sed -n "/^void $$f\$$/,/^}/p" $(CORE)/Celbody.cpp; done) > $(B)/Celbody.cpp
	sed -n '/Navigation computer sequences/,/end navmode/p' $(CORE)/Vessel.cpp > $(B)/Autopilots.inc
	sed -n '/^void Vessel::HoverHoldAltitude ()/,/^}/p' $(CORE)/Vessel.cpp > $(B)/HoverHoldAltitude.inc
	sed -n '/^void Vessel::RelDockingPos /,/^}/p' $(CORE)/Vessel.cpp > $(B)/RelDockingPos.inc
	(for f in InitAttachmentToParent SetAttachmentParams UpdatePassive DetachFromParent; do \
	    sed -n "/^[a-z].* Vessel::$$f *(/,/^}/p" $(CORE)/Vessel.cpp; done) > $(B)/Attachments.inc
	(for f in Add ResetMassAndCG CalcPMI ComponentStateVectors GetPMI; do \
	    sed -n "/^[a-z].* SuperVessel::$$f *(/,/^}/p" $(CORE)/SuperVessel.cpp; done) > $(B)/SuperVessel.inc
	(for f in UpdateAerodynamicForces UpdateAerodynamicForces_OLD; do \
	    sed -n "/^[a-z].* Vessel::$$f *(/,/^}/p" $(CORE)/Vessel.cpp; done) > $(B)/Aerodynamics.inc
	(for f in SetTouchdownPoints AddSurfaceForces; do \
	    sed -n "/^bool Vessel::$$f (/,/^}/p" $(CORE)/Vessel.cpp; done) > $(B)/SurfaceForces.inc
	(for f in TileIdx Elevation; do \
	    LC_ALL=C sed -n "/^[a-z].* ElevationManager::$$f (/,/^}/p" $(CORE)/elevmgr.cpp; done) > $(B)/Elevation.inc
	sed -n '/Vector omegaA_global = mul/,/Vector deltaPosB = /p' $(CORE)/Vessel.cpp > $(B)/Impulse.inc
	sed -n '/^DLLEXPORT double oapiGet[IW][a-z]*Drag /,/^}/p' $(CORE)/OrbiterAPI.cpp > $(B)/Drag.inc
	(LC_ALL=C sed -n '/^void [VH]LiftCoeff /,/^}/p' $(ORBITER)/Src/Vessel/DeltaGlider/DeltaGlider.cpp; \
	    LC_ALL=C sed -n '/^void ShuttlePB::[vh]lift /,/^}/p' $(ORBITER)/Src/Vessel/ShuttlePB/ShuttlePB.cpp) \
	    > $(B)/Lift.inc
	for f in Baseobj.h Baseobj.cpp; do LC_ALL=C sed '/^#include/d' $(CORE)/$$f > $(B)/$$f.inc; done
	mkdir -p $(B)/Config/Invented/Data
	for p in $(VSOP); do n=$${p%%:*}; f=$${p##*:}; s=$$(echo $$f | cut -c1-7); mkdir -p $(B)/Config/$$n/Data; \
	    cp $(CELBODY)/Vsop87/Data/$$f.dat $(B)/Config/$$n/Data/$$s.dat; done
	touch $@

# The programs read their data files from the current directory.
$(B)/%.json: $(B)/%
	cd $(B) && ./$* > $*.json.tmp && mv $*.json.tmp $*.json

golden: $(PROGRAMS:%=$(B)/%.json)
	cp $^ $(GOLDEN)/

check: $(PROGRAMS:%=$(B)/%.json)
	@for f in $(PROGRAMS); do cmp $(B)/$$f.json $(GOLDEN)/$$f.json || exit 1; done
	@echo "the golden vectors are those of upstream"

clean:
	rm -rf $(B)

.PHONY: all golden check clean
