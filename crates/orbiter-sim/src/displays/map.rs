//! The Map mode of a display.
//!
//! Port of: Src/Orbiter/MfdMap.cpp, Src/Orbiter/VectorMap.cpp
//! Not ported: a target whose name is typed
//!
//! What it shows is decided in [`orbiter_core::mfd::map`].

use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;
use orbiter_core::elements::Orbit;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::ground_track::{Globe, Track};
use orbiter_core::mfd::Button;
use orbiter_core::mfd::map::{
    Caption, Facts, Mark, Show, Target, Traveler, View, captions, chart, draw, settings,
};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;
use orbiter_core::stations::{Fix, Kind};

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::bases::{Maps, SurfaceBase};
use crate::celestials::{Rotation, Sky};
use crate::radio::Stations;

// ANCHOR: mode
/// The Map MFD. C++: `Instrument_Map`.
#[derive(Clone, Debug)]
pub struct MapMode {
    /// The body that the pilot has chosen, or none for the one around which the ship
    /// flies.
    pub reference: Option<Entity>,
    /// A base, a ship or a moon.
    pub target: Option<Entity>,
    /// The part of the map that is on the screen.
    pub view: View,
    /// Whether the ship stays in the middle.
    pub is_tracking: bool,
    /// What is on the map.
    pub show: Show,
    /// The selected line of the page with the settings, if this page is on the screen.
    page: Option<usize>,
    /// Where the ship and the target have been.
    trails: [Trail; 2],
}

impl Default for MapMode {
    fn default() -> Self {
        Self {
            reference: None,
            target: None,
            view: View::default(),
            is_tracking: false,
            show: Show::default(),
            page: None,
            trails: default(),
        }
    }
}
// ANCHOR_END: mode

/// The center of a body.
const ZERO: Place = Place {
    longitude: 0.0,
    latitude: 0.0,
    radius: 0.0,
};

// ANCHOR: trail
/// The places below something that the instrument has watched.
#[derive(Clone, Debug, Default)]
struct Trail {
    /// The body and the thing above it.
    of: Option<[Entity; 2]>,
    places: VecDeque<Place>,
}

impl Trail {
    /// Remembers one more place.
    fn follow(&mut self, of: [Entity; 2], place: Place) {
        /// Between two places, in radians.
        const STEP: f64 = 0.05;
        /// After a pause nobody knows where it has been.
        const GAP: f64 = 0.8;
        const LONGEST: usize = 128;
        let last = self.places.back().filter(|_| self.of == Some(of));
        let way = last.map(|last| last.course_to(place).angle);
        if way.is_none_or(|way| way > GAP) {
            self.places.clear();
        } else if way.is_some_and(|way| way < STEP) {
            return;
        }
        self.of = Some(of);
        self.places.push_back(place);
        if self.places.len() > LONGEST {
            self.places.pop_front();
        }
    }
}
// ANCHOR_END: trail

// ANCHOR: facts
/// A body as the map sees it.
#[derive(Clone, Copy)]
struct Ground<'w> {
    cockpit: Cockpit<'w>,
    body: Entity,
    /// How it points now.
    attitude: DQuat,
}

impl<'w> Ground<'w> {
    /// The place below something.
    fn below(self, thing: Entity) -> Option<Mark<'w>> {
        let away = self.cockpit.motion(thing, self.body)?.position;
        Some(Mark {
            name: self.cockpit.name(thing),
            place: (self.attitude.inverse() * away).into(),
        })
    }

    /// Everything about something that moves around the body.
    fn traveler(self, thing: Entity, trail: &Trail) -> Option<Traveler<'w>> {
        let Self {
            cockpit,
            body,
            attitude,
        } = self;
        let at = self.below(thing)?;
        let mut traveler = Traveler {
            at,
            course: None,
            past: trail.places.iter().copied().collect(),
            track: Track::default(),
            pole: None,
        };
        // Whoever goes around another body has no track here.
        if cockpit.center(thing) != Some(body) {
            return Some(traveler);
        }
        let motion = cockpit.motion(thing, body)?;
        let Rotation(spin) = cockpit.world.get(body)?;
        let orbit = Orbit::from_state(motion, cockpit.mu(body)?);
        let globe = Globe {
            radius: cockpit.radius(body)?,
            attitude,
            rate: spin.rate(),
        };
        traveler.track = Track::ahead(&orbit, &globe);
        traveler.pole = Some(attitude.inverse() * motion.angular_momentum());
        let around = cockpit.nearby().filter(|_| thing == cockpit.ship);
        traveler.course =
            around.map(|around| around.velocity.x.atan2(around.velocity.z));
        Some(traveler)
    }
}

impl MapMode {
    fn ground<'w>(&self, cockpit: Cockpit<'w>) -> Option<Ground<'w>> {
        let body = self.reference.or_else(|| cockpit.center(cockpit.ship))?;
        let Rotation(spin) = cockpit.world.get(body)?;
        Some(Ground {
            cockpit,
            body,
            attitude: spin.attitude_at(cockpit.clock().date()),
        })
    }

    /// All bases of a body.
    fn bases(ground: Ground<'_>) -> Vec<(Entity, Mark<'_>)> {
        let Cockpit { world, .. } = ground.cockpit;
        let bases = world.try_query::<(Entity, &SurfaceBase)>();
        let bases = bases
            .into_iter()
            .flat_map(|mut bases| bases.iter(world).collect::<Vec<_>>());
        let bases = bases.filter(|(_, base)| base.body == ground.body);
        let radius = ground.cockpit.radius(ground.body).unwrap_or(1.0);
        let marks = bases.map(|(entity, SurfaceBase { base, .. })| {
            let mark = Mark {
                name: &base.name,
                place: base.place(radius),
            };
            (entity, mark)
        });
        marks.collect()
    }

    /// Everything that can be a target, beginning with the nearest one.
    // DIVERGES: the original asks first whether it is a base, a ship or a moon.
    fn targets(&self, cockpit: Cockpit) -> Vec<Entity> {
        let Some(ground) = self.ground(cockpit) else {
            return Vec::new();
        };
        let own = ground.below(cockpit.ship).map(|own| own.place);
        // Without a ship there is no nearest thing, and any place is as good.
        let own = DVec3::from(own.unwrap_or(ZERO));
        let position = |mark: Mark| DVec3::from(mark.place);
        let around = cockpit.around(ground.body).into_iter();
        let things = around.filter_map(|thing| Some((thing, ground.below(thing)?)));
        let mut things: Vec<_> = things
            .chain(Self::bases(ground))
            .map(|(thing, mark)| (own.distance(position(mark)), thing))
            .collect();
        things.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        things.into_iter().map(|(_, thing)| thing).collect()
    }

    /// Looks up everything that is on the map.
    fn facts<'w>(&self, ground: Ground<'w>) -> Option<Facts<'w>> {
        let Ground { cockpit, body, .. } = ground;
        let world = cockpit.world;
        let is_here = |thing: &Entity| cockpit.center(*thing) == Some(body);
        let marks = |things: Vec<Entity>| {
            let things = things.into_iter().filter(is_here);
            things.filter_map(|thing| ground.below(thing)).collect()
        };
        let own = ground.traveler(cockpit.ship, &self.trails[0]);
        let bases = Self::bases(ground);
        let target = self.target.and_then(|target| {
            if let Some((_, mark)) = bases.iter().find(|(base, _)| *base == target) {
                let from = own.as_ref().map_or(mark.place, |own| own.at.place);
                let fix = Fix::new(from, mark.place);
                return Some(Target::Base(*mark, fix));
            }
            let traveler = ground.traveler(target, &self.trails[1])?;
            Some(Target::Traveler(traveler))
        });
        let stations = world.get::<Stations>(body);
        let stations = stations.map_or(&[][..], |Stations(all)| all);
        let sun = world.get_resource::<Sky>()?.entities().first();
        Some(Facts {
            name: cockpit.name(body),
            radius: cockpit.radius(body)?,
            atlas: world.get::<Maps>(body).map(|Maps(atlas)| &**atlas),
            sun: ground.below(*sun?)?.place,
            bases: bases.into_iter().map(|(_, mark)| mark).collect(),
            beacons: stations
                .iter()
                .filter_map(|station| match &station.kind {
                    Kind::Beacon(name) => Some(Mark {
                        name,
                        place: station.place,
                    }),
                    _ => None,
                })
                .collect(),
            moons: marks(cockpit.bodies()),
            ships: marks(cockpit.ships()),
            own,
            target,
        })
    }
}
// ANCHOR_END: facts

// ANCHOR: chart
/// The map without an instrument around it, for a window. C++: `DlgMap`.
impl MapMode {
    /// The map on a screen of any size, and a few lines about what is important on it.
    pub fn chart(&self, cockpit: Cockpit) -> Option<(Sketch, Vec<Caption>)> {
        let facts = self.facts(self.ground(cockpit)?)?;
        Some((chart(&facts, &self.view, self.show), captions(&facts)))
    }

    /// The body of the map.
    pub fn body(&self, cockpit: Cockpit) -> Option<Entity> {
        Some(self.ground(cockpit)?.body)
    }

    /// The bases, the ships and the moons that can be on it, by their names.
    pub fn things(&self, cockpit: Cockpit) -> Vec<(String, Entity)> {
        let targets = self.targets(cockpit).into_iter();
        let mut things: Vec<_> = targets
            .map(|thing| (self.name(cockpit, thing).to_owned(), thing))
            .collect();
        things.sort_unstable();
        things
    }

    /// The name of a thing. A base has it in its own component.
    fn name<'w>(&self, cockpit: Cockpit<'w>, thing: Entity) -> &'w str {
        match cockpit.world.get::<SurfaceBase>(thing) {
            Some(SurfaceBase { base, .. }) => &base.name,
            None => cockpit.name(thing),
        }
    }

    /// What is nearest to a place on the screen, but not more than `reach` away.
    pub fn pick(&self, cockpit: Cockpit, at: DVec2, reach: f64) -> Option<Entity> {
        let away = self.things(cockpit).into_iter().filter_map(|(_, thing)| {
            let place = self.place(cockpit, thing)?;
            let away = self.view.visible(place)?.distance(at);
            (away <= reach).then_some((away, thing))
        });
        let nearest = away.min_by(|(one, _), (other, _)| one.total_cmp(other));
        nearest.map(|(_, thing)| thing)
    }

    /// Where something is on the map.
    pub fn place(&self, cockpit: Cockpit, thing: Entity) -> Option<Place> {
        let ground = self.ground(cockpit)?;
        match cockpit.world.get::<SurfaceBase>(thing) {
            Some(SurfaceBase { base, .. }) => {
                Some(base.place(cockpit.radius(ground.body)?))
            }
            None => Some(ground.below(thing)?.place),
        }
    }
}
// ANCHOR_END: chart

impl Instrument for MapMode {
    fn about(&self) -> About {
        About {
            name: "Map",
            kind: "Map",
            key: 'M',
        }
    }

    // ANCHOR: buttons
    fn buttons(&self) -> &[Button] {
        const MAP: [Button; 10] = [
            Button::new("REF", 'R', ["Map reference", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("ZM-", 'X', ["Zoom out", ""]),
            Button::new("ZM+", 'Z', ["Zoom in", ""]),
            Button::new("TRK", 'K', ["Track mode on/off", ""]),
            Button::new("DSP", 'D', ["Display parameters", ""]),
            Button::new("UP", '-', ["Scroll up", ""]).speeding_up(),
            Button::new("DN", '=', ["Scroll down", ""]).speeding_up(),
            Button::new("<", '[', ["Scroll left", ""]).speeding_up(),
            Button::new(">", ']', ["Scroll right", ""]).speeding_up(),
        ];
        const PAGE: [Button; 4] = [
            Button::new("UP", '-', ["Move selection up", ""]),
            Button::new("DN", '=', ["Move selection down", ""]),
            Button::new("MOD", 'M', ["Modify selected", "parameter"]),
            Button::new("OK", 'O', ["Return to map", ""]),
        ];
        match self.page {
            Some(_) => &PAGE,
            // Whoever follows the ship cannot move the map.
            None if self.is_tracking => &MAP[..6],
            None => &MAP,
        }
    }
    // ANCHOR_END: buttons

    fn observe(&mut self, cockpit: Cockpit) {
        let Some(ground) = self.ground(cockpit) else {
            return;
        };
        let things = [Some(cockpit.ship), self.target];
        for (trail, thing) in self.trails.iter_mut().zip(things) {
            let Some(thing) = thing else { continue };
            // A base stays where it is.
            if let Some(Mark { place, .. }) = ground.below(thing) {
                trail.follow([ground.body, thing], place);
            }
        }
        if let Some(Mark { place, .. }) = ground.below(cockpit.ship)
            && self.is_tracking
        {
            self.view.center = [place.longitude, place.latitude];
        }
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        if let Some(line) = self.page {
            return settings(self.show, line);
        }
        let facts = self.ground(cockpit).and_then(|ground| self.facts(ground));
        match facts {
            Some(facts) => draw(&facts, &self.view, self.show, self.is_tracking),
            None => nothing("Map"),
        }
    }

    // ANCHOR: press
    /// C++: `Instrument_Map::KeyBuffered`, `KeyImmediate`.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        if let Some(line) = &mut self.page {
            match key {
                '-' => *line = line.checked_sub(1).unwrap_or(Show::COUNT - 1),
                '=' => *line = (*line + 1) % Show::COUNT,
                'M' => self.show.change(*line),
                'O' => self.page = None,
                _ => return Answer::Ignored,
            }
            return Answer::Done;
        }
        // Two units of the screen.
        let step = 2.0 * TAU / 256.0 / self.view.zoom;
        let [longitude, latitude] = &mut self.view.center;
        match key {
            'R' => return Answer::Ask("REFERENCE", cockpit.bodies()),
            'T' => return Answer::Ask("TARGET", self.targets(cockpit)),
            'X' => self.view.zoom = (self.view.zoom / 2.0).max(1.0),
            'Z' => self.view.zoom = (self.view.zoom * 2.0).min(View::LARGEST),
            'K' => self.is_tracking = !self.is_tracking,
            'D' => self.page = Some(0),
            '-' => *latitude = (*latitude + step).min(FRAC_PI_2),
            '=' => *latitude = (*latitude - step).max(-FRAC_PI_2),
            '[' => *longitude = (*longitude - step + PI).rem_euclid(TAU) - PI,
            ']' => *longitude = (*longitude + step + PI).rem_euclid(TAU) - PI,
            _ => return Answer::Ignored,
        }
        Answer::Done
    }
    // ANCHOR_END: press

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'R' => {
                self.reference = Some(choice);
                self.target = None;
            }
            // The same choice again takes the target away.
            _ => self.target = (self.target != Some(choice)).then_some(choice),
        }
    }

    fn destination(&self) -> Option<Entity> {
        self.target
    }

    /// C++: `Instrument_Map::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        self.reference = notes.get("REF").and_then(find);
        // Old scenarios have other words for a ship or a moon, and for a base.
        let target = ["TARGET", "OTARGET", "BTARGET"];
        self.target = target
            .into_iter()
            .find_map(|key| notes.get(key).and_then(find));
        let numbers = |key: &str| {
            let words = notes.get(key).unwrap_or_default().split_whitespace();
            words
                .map_while(|word| word.parse().ok())
                .collect::<Vec<f64>>()
        };
        if let [zoom, ..] = *numbers("ZOOM") {
            self.view.zoom = zoom.clamp(1.0, View::LARGEST);
        }
        self.is_tracking = true;
        if let [longitude, latitude, ..] = *numbers("POS") {
            self.view.center = [longitude, latitude];
            self.is_tracking = false;
        }
        if let [flags, ..] = *numbers("DISP") {
            self.show = Show::from_flags(flags as u32);
        }
    }

    fn write(&self, notes: &mut Notes, name: &dyn Fn(Entity) -> String) {
        notes.put("REF", self.reference.map(name));
        for old in ["OTARGET", "BTARGET", "TRACK"] {
            notes.remove(old);
        }
        notes.put("TARGET", self.target.map(name));
        let is_near = self.view.zoom > 1.0;
        notes.put("ZOOM", is_near.then_some(self.view.zoom));
        let [longitude, latitude] = self.view.center;
        let place = (!self.is_tracking).then(|| format!("{longitude} {latitude}"));
        notes.put("POS", place);
        let is_usual = self.show == Show::default();
        notes.put("DISP", (!is_usual).then(|| self.show.flags()));
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::sketch::Mark as Drawn;

    use super::*;
    use crate::advance;
    use crate::bases::tests::{airfield, notes};
    use crate::displays::{Displays, Side};

    fn shows(mode: &MapMode, world: &World, ship: Entity, text: &str) -> bool {
        mode.draw(Cockpit { world, ship }).marks().any(
            |(_, mark)| matches!(mark, Drawn::Words(words) if words.text.contains(text)),
        )
    }

    // ANCHOR: test_target
    #[test]
    fn a_base_as_the_target_is_the_destination() {
        let (mut app, field, ship) = airfield(20.0);
        let world = app.world_mut();
        let mut mode = MapMode::default();
        let Answer::Ask(_, targets) = mode.press('T', world, ship) else {
            panic!("it asks");
        };
        // The field is closer than the moon of the planet.
        assert_eq!(targets.first(), Some(&field));
        assert!(targets.len() > 1);
        mode.choose('T', field);
        assert_eq!(mode.destination(), Some(field));
        assert!(shows(&mode, world, ship, "BSE: Field"));
        assert!(shows(&mode, world, ship, "Dst 20.00k, Brg "));
        mode.choose('T', field);
        assert_eq!(mode.destination(), None);
    }

    #[test]
    fn a_scenario_can_name_a_base() {
        let (mut app, field, _) = airfield(10.0);
        let world = app.world_mut();
        let notes = notes("TYPE Map\nTARGET Field\nZOOM 4\nPOS 0.5 0.7\nDISP 1");
        let find = |name: &str| (name == "Field").then_some(field);
        world.resource_scope(|world, mut displays: Mut<Displays>| {
            displays.at_mut(Side::Right).open(&notes, &find);
            let goal = displays.destination(world).expect("a base");
            assert_eq!(goal.base.name, "Field");
        });
    }
    // ANCHOR_END: test_target

    #[test]
    fn the_map_follows_the_ship() {
        let (mut app, _, ship) = airfield(10.0);
        let mut mode = MapMode::default();
        assert_eq!(mode.buttons().len(), 10);
        assert_eq!(mode.press('K', app.world_mut(), ship), Answer::Done);
        assert_eq!(mode.buttons().len(), 6);
        for _ in 0..3 {
            let world = app.world();
            mode.observe(Cockpit { world, ship });
            advance(app.world_mut(), 0.1);
        }
        let [longitude, latitude] = mode.view.center.map(f64::to_degrees);
        // Ten kilometers are more than half a degree on this small planet.
        assert!((longitude - 30.0).abs() < 0.1 && (latitude - 39.43).abs() < 0.1);
        // It has moved by some meters only, and that is one place.
        assert_eq!(mode.trails[0].places.len(), 1);
    }

    #[test]
    fn the_page_with_the_settings_has_its_own_buttons() {
        let (mut app, _, ship) = airfield(10.0);
        let world = app.world_mut();
        let mut mode = MapMode::default();
        for key in "D=======M".chars() {
            assert_eq!(mode.press(key, world, ship), Answer::Done);
        }
        assert!(mode.show.beacons);
        assert!(shows(&mode, world, ship, "Navaid markers"));
        assert_eq!(mode.press('O', world, ship), Answer::Done);
        assert!(shows(&mode, world, ship, "Map: "));
    }
}
