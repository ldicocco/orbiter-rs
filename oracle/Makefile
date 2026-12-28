# The oracle: Orbiter's own C++ functions, compiled here to produce the golden vectors
# that the Rust code is tested against (Volume 1, Chapter 4).
#
#     make -j4          build the three programs in build/
#     make -j4 golden   run them and rewrite ../golden/*.json
#     make -j4 check    run them and compare with ../golden/*.json, changing nothing
#
#     math        vectors, dates, orbital elements, constants     -> math.json
#     dynamics    integrators, gravity, atmospheres, ELP2000-82   -> dynamics.json
#     ephemeris   the moons of Jupiter (Lieske) and Saturn (TASS)  -> ephemeris.json
#
# The sources are the pinned ones of ../upstream (tools/upstream.py fetch). They are
# compiled as they are, except for the patches below, none of which changes a number:
#
#   Vecmat.h        a default argument on a friend declaration, which clang rejects
#   ELP82, Galsat,  Windows paths to the data files, two modules that export a function
#   Satsat          of the same name, and an `inline` that hides it from the harness

ORBITER ?= $(abspath ../upstream)
CORE     = $(ORBITER)/Src/Orbiter
CELBODY  = $(ORBITER)/Src/Celbody
ATM      = $(foreach m,Earth/Atmosphere/EarthAtmJ71G Mars/Atmosphere/MarsAtm2006 \
             Venus/Atmosphere/VenusAtm2006,$(CELBODY)/Vsop87/$(m))
B        = build
GOLDEN   = ../golden

CXX      ?= clang++
# -ffp-contract=off: on arm64, clang joins a*b+c into one fused operation by default. Rust
# never does, and the last digits would differ.
# algorithm: TimeData.cpp uses std::min without including it. The ephemeris modules must
# not see it: with `using namespace std`, their `sample` collides with std::sample.
CXXFLAGS = -std=c++17 -O2 -ffp-contract=off -I$(B) -Ishim -w -DORBITER_ROOT_DIR='"$(ORBITER)"'
WITH_ALGORITHM = -include algorithm

PROGRAMS = math dynamics ephemeris
MATH_SRC = Vecmat Astro Element TimeData
DYN_SRC  = $(MATH_SRC) PinesGrav BodyIntegrator ELP82 EarthAtmJ71G MarsAtm2006 VenusAtm2006
EPH_SRC  = Galsat Lieske Satsat Tass17
DATA     = ELP82.dat ephem_e15.dat tass17.dat

objects  = $(1:%=$(B)/%.o)

all: $(PROGRAMS:%=$(B)/%)

$(B)/math: $(B)/math.o $(call objects,$(MATH_SRC))
$(B)/dynamics: $(B)/dynamics.o $(call objects,$(DYN_SRC))
$(B)/ephemeris: $(B)/ephemeris.o $(call objects,$(EPH_SRC))
$(PROGRAMS:%=$(B)/%):
	$(CXX) -o $@ $^

HARNESS = $(call objects,$(PROGRAMS))
COPIED  = $(call objects,$(sort $(DYN_SRC) $(EPH_SRC)))
$(call objects,ephemeris $(EPH_SRC)): WITH_ALGORITHM =
$(HARNESS): $(B)/%.o: %.cpp $(B)/sources
	$(CXX) $(CXXFLAGS) $(WITH_ALGORITHM) -c -o $@ $<
$(COPIED): $(B)/%.o: $(B)/sources
	$(CXX) $(CXXFLAGS) $(WITH_ALGORITHM) -c -o $@ $(B)/$*.cpp

# One stamp for all copies: they belong to one commit of upstream.
$(B)/sources: Makefile $(wildcard shim/*.h) $(ORBITER)/.git/HEAD
	@test -d "$(CORE)" || { echo "no sources in $(ORBITER): run tools/upstream.py fetch"; exit 1; }
	mkdir -p $(B)
	cp $(foreach f,$(MATH_SRC) PinesGrav,$(CORE)/$(f).cpp $(CORE)/$(f).h) $(CORE)/BodyIntegrator.cpp $(B)/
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
