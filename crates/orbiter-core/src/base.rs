//! Surface bases: the file that describes one, and where on the globe its objects are.
//!
//! Port of: Src/Orbiter/Base.cpp, Src/Orbiter/Baseobj.cpp, Src/Orbiter/Planet.cpp
//! Not ported: the flat tiles of old bases (`SURFTILELIST`), which the terrain replaces;
//!   shadows as flat triangles on the ground
//!
//! The axes of a base are left-handed like all others here: x to the south, y up, z to
//! the east. Its objects become triangles in [`shapes`], and what moves or shines is in
//! [`trains`] and [`lights`].

pub mod lights;
mod pads;
pub mod shapes;
pub mod trains;

use std::collections::BTreeSet;

use glam::{DQuat, DVec2, DVec3};

use crate::config::{Config, Item, Line, Mistake, Problem};
use crate::files::{FileError, Installation};
use crate::frames::{Frame, Place};
use crate::stations::Beacon;
use lights::{BeaconRow, RunwayLights};
use shapes::{Building, Form, Panels, Scenery};
use trains::Train;

// ANCHOR: site
/// Where a base is on the globe of a body. C++: `Base::Rel_EquPos`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The longitude and the latitude of its center, in degrees, as in the file.
    pub center: [f64; 2],
    /// The radius of the body, in meters.
    pub radius: f64,
}

impl Site {
    /// The place on the globe below a point of the base.
    pub fn below(&self, point: DVec3) -> Place {
        let [longitude, latitude] = self.center.map(f64::to_radians);
        Place {
            longitude: longitude + point.z / (self.radius * latitude.cos()),
            latitude: latitude - point.x / self.radius,
            radius: self.radius,
        }
    }

    /// How far the round body falls below the flat plane of the base.
    /// C++: `BaseObject::ElevCorrection`.
    pub fn fall(&self, point: DVec3) -> f64 {
        let distance = point.x.hypot(point.z);
        self.radius.hypot(distance) - self.radius
    }

    /// The axes of the base, if the ground at its center has this height. The parent is
    /// the frame of the body.
    pub fn frame(&self, height: f64) -> Frame {
        let center = Place {
            radius: self.radius + height,
            ..self.below(DVec3::ZERO)
        };
        let Frame { origin, rotation } = center.horizon();
        // The horizon has x to the east and z to the north.
        let quarter = DQuat::from_rotation_arc(DVec3::X, DVec3::NEG_Z);
        Frame {
            origin,
            rotation: rotation * quarter,
        }
    }
}
// ANCHOR_END: site

// ANCHOR: base
/// A place on the ground with a name, and what stands there.
#[derive(Clone, Debug, PartialEq)]
pub struct Base {
    /// Its name.
    pub name: String,
    /// The longitude and the latitude of its center, in degrees.
    pub location: [f64; 2],
    /// How far it reaches from there, in meters. C++: `size`.
    pub size: f64,
    /// The size of a typical object, in meters: it decides from how far we see something.
    pub object_size: f64,
    /// Whether the objects follow the round globe. If not, they stand on a plane.
    pub follows_globe: bool,
    /// The objects, in the order of the file.
    pub objects: Vec<Object>,
    /// Its radio beacons. The transmitters of pads and runways belong to these objects.
    pub beacons: Vec<Beacon>,
    /// Lines that mean nothing to us.
    // DIVERGES: the original skips such a line without a word. If it is the name of an
    // object, all objects that follow are missing, too.
    pub strange: Vec<Strange>,
}

/// A line that means nothing: its number and its text.
pub type Strange = (usize, String);

/// One entry of the list of objects. C++: `BaseObject`.
#[derive(Clone, Debug, PartialEq)]
pub enum Object {
    /// `BLOCK`, `HANGAR`, `HANGAR2`, `HANGAR3`, `TANK`.
    Building(Building),
    /// `LPAD1`, `LPAD2`, `LPAD2A`.
    Pad(Pad),
    /// `RUNWAY`.
    Runway(Runway),
    /// `RUNWAYLIGHTS`.
    RunwayLights(RunwayLights),
    /// `BEACONARRAY`.
    BeaconRow(BeaconRow),
    /// `TRAIN1`, `TRAIN2`.
    Train(Train),
    /// `SOLARPLANT`.
    Panels(Panels),
    /// `MESH`.
    Scenery(Scenery),
}
// ANCHOR_END: base

// ANCHOR: stand
/// Where an object stands, how large it is, and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Its place in the axes of the base, in meters. The ground has the height 0.
    pub place: DVec3,
    /// Its size along its own axes, in meters, or for some objects a factor.
    pub size: DVec3,
    /// The angle from its x axis to that of the base, in radians. It turns z towards −x.
    pub turn: f64,
    /// Whether a ship can hit it.
    pub is_solid: bool,
}

impl Stand {
    fn read(fields: &Fields) -> Result<Self, Mistake> {
        let size = fields.last("SCALE").map(|item| match item.numbers() {
            Ok(size) => Ok(DVec3::from_array(size)),
            Err(mistake) if item.all_numbers().count() == 1 => {
                item.number().map(DVec3::splat).map_err(|_| mistake)
            }
            Err(mistake) => Err(mistake),
        });
        Ok(Self {
            place: fields.point("POS")?,
            size: size.transpose()?.unwrap_or(DVec3::ONE),
            turn: fields.number("ROT")?.unwrap_or(0.0).to_radians(),
            is_solid: fields.last("COLLISION").is_some(),
        })
    }

    /// A direction of the object in the axes of the base.
    pub fn turned(&self, direction: DVec3) -> DVec3 {
        let (sin, cos) = self.turn.sin_cos();
        let DVec3 { x, y, z } = direction;
        DVec3::new(x * cos - z * sin, y, x * sin + z * cos)
    }
}
// ANCHOR_END: stand

/// The picture on a wall. C++: `texid`, `tuscale`, `tvscale`.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    /// The name of the picture, below the folder `Textures`.
    pub picture: String,
    /// How often it is repeated in both directions.
    pub repeats: DVec2,
}

impl Skin {
    fn read(item: &Item) -> Self {
        let Item { key, value, .. } = Item { key: "", ..*item }.entry();
        let mut repeats = Item { value, ..*item }.all_numbers();
        let mut next = || repeats.next().unwrap_or(1.0);
        Self {
            picture: key.to_owned(),
            repeats: DVec2::new(next(), next()),
        }
    }
}

// ANCHOR: pad
/// A place for ships that land on their tail or on their hover engines. C++: `Lpad`.
#[derive(Clone, Debug, PartialEq)]
pub struct Pad {
    /// Where it is. The first number of the size is a factor for the whole pad.
    pub stand: Stand,
    /// Which of the three pads it is.
    pub form: PadForm,
    /// The number that is painted on it, from 1 on.
    pub number: usize,
    /// The frequency of its transmitter in MHz, if it has one.
    pub frequency: Option<f64>,
    /// Its picture.
    pub picture: Option<String>,
}

/// The pads of the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadForm {
    /// `LPAD1`: an octagon with a border and an entrance.
    Octagon,
    /// `LPAD2`: a square.
    Square,
    /// `LPAD2A`: a square with a larger number.
    Target,
}

/// A strip for ships with wheels. C++: `Runway`.
#[derive(Clone, Debug, PartialEq)]
pub struct Runway {
    /// Its two ends, in meters. The ground has the height 0.
    pub ends: [DVec3; 2],
    /// Its width, in meters.
    pub width: f64,
    /// The frequencies in MHz of the transmitters for ships that land from the first
    /// end to the second one, and from the second to the first.
    pub frequencies: [Option<f64>; 2],
    /// Its picture.
    pub picture: Option<String>,
    /// What is painted on it, piece after piece. A runway without pieces is not drawn:
    /// the picture of the terrain already shows it.
    pub pieces: Vec<RunwayPiece>,
}

/// A piece of a runway, with a part of its picture. C++: `RWSEG`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunwayPiece {
    /// How often this part of the picture is repeated, every second time backwards.
    pub count: u32,
    /// The length of all of them together, as a part of the runway.
    pub length: f64,
    /// The part of the picture: from left to right, and from top to bottom.
    pub part: [[f64; 2]; 2],
}
// ANCHOR_END: pad

// ANCHOR: words
/// The words of the language: every object with the entries that it can have. A digit may
/// follow `TEX`, `ILS` and `RWSEG`.
const WORDS: [(&str, &str); 15] = [
    ("BLOCK", "POS SCALE ROT TEX COLLISION"),
    ("HANGAR", "POS SCALE ROT TEX COLLISION"),
    ("HANGAR2", "POS SCALE ROT TEX COLLISION ROOFH"),
    ("HANGAR3", "POS SCALE ROT TEX COLLISION"),
    ("TANK", "POS SCALE ROT TEX COLLISION NSTEP"),
    ("LPAD1", "POS SCALE ROT TEX COLLISION NAV"),
    ("LPAD2", "POS SCALE ROT TEX COLLISION NAV"),
    ("LPAD2A", "POS SCALE ROT TEX COLLISION NAV"),
    ("RUNWAY", "END WIDTH ILS NRWSEG RWSEG RWTEX"),
    ("RUNWAYLIGHTS", "END WIDTH COUNT PAPI VASI"),
    ("BEACONARRAY", "END COUNT SIZE COL"),
    ("TRAIN1", "END MAXSPEED SLOWZONE TEX COLLISION"),
    ("TRAIN2", "END HEIGHT MAXSPEED SLOWZONE TEX COLLISION"),
    ("SOLARPLANT", "POS SCALE SPACING GRID ROT TEX"),
    (
        "MESH",
        "FILE POS SCALE ROT TEX COLLISION WRAPTOSURFACE SHADOW OWNSHADOW UNDERSHADOWS \
         PRELOAD LPAD OWNMATERIAL",
    ),
];
// ANCHOR_END: words

/// Whether an object of this kind can have such an entry.
fn is_known(words: &str, key: &str) -> bool {
    let key = key.trim_end_matches(|c: char| c.is_ascii_digit());
    words.split(' ').any(|word| word.eq_ignore_ascii_case(key))
}

// ANCHOR: fields
/// The entries of an object.
struct Fields<'a>(Vec<Item<'a>>);

impl<'a> Fields<'a> {
    /// The last entry with this key counts.
    fn last(&self, key: &str) -> Option<&Item<'a>> {
        self.0.iter().rfind(|item| item.is(key))
    }

    fn number(&self, key: &str) -> Result<Option<f64>, Mistake> {
        self.last(key).map(Item::number).transpose()
    }

    fn numbers<const N: usize>(&self, key: &str) -> Result<Option<[f64; N]>, Mistake> {
        self.last(key).map(Item::numbers).transpose()
    }

    fn point(&self, key: &str) -> Result<DVec3, Mistake> {
        let point = self.numbers(key)?;
        Ok(point.map_or(DVec3::ZERO, DVec3::from_array))
    }

    fn ends(&self) -> Result<[DVec3; 2], Mistake> {
        Ok([self.point("END1")?, self.point("END2")?])
    }

    /// A number of something.
    fn count(&self, key: &str) -> Result<Option<u32>, Mistake> {
        Ok(self.number(key)?.map(count))
    }

    fn skin(&self, key: &str) -> Option<Skin> {
        self.last(key).map(Skin::read)
    }
}
// ANCHOR_END: fields

/// A number of things. Nobody builds a thousand of anything in a row, so a larger number is
/// a mistake in the file. It must not fill the memory.
// DIVERGES: the original has no such limit.
fn count(number: f64) -> u32 {
    // `as` makes 0 of everything below.
    number.min(1000.0) as u32
}

// ANCHOR: read
impl Base {
    /// A base of which we know only the name and the place.
    fn bare(name: &str, location: [f64; 2]) -> Self {
        Self {
            name: name.to_owned(),
            location,
            size: 1000.0,
            object_size: 100.0,
            follows_globe: false,
            objects: Vec::new(),
            beacons: Vec::new(),
            strange: Vec::new(),
        }
    }

    /// Reads the text of a file. C++: `Base::Base`.
    pub fn read(text: &str) -> Result<Self, Mistake> {
        let config = Config::parse(text);
        let nowhere = Mistake {
            line: 1,
            text: "Location".to_owned(),
            problem: Problem::Numbers {
                wanted: 2,
                found: 0,
            },
        };
        let name = config.get("Name").map_or("", |name| name.value);
        let location = config.numbers("Location")?.ok_or(nowhere)?;
        let bare = Self::bare(name, location);
        let mut base = Self {
            size: config.number("Size")?.unwrap_or(bare.size),
            object_size: config.number("ObjectSize")?.unwrap_or(bare.object_size),
            follows_globe: config.flag("MapObjectsToSphere")?,
            beacons: Beacon::read(&config)?,
            ..bare
        };
        let mut lines = config.list("OBJECTLIST").into_iter().flatten().copied();
        let mut pads = 1..;
        while let Some(line) = lines.next() {
            let word = line.entry();
            let known = WORDS.iter().find(|(name, _)| word.is(name));
            let inside = lines.by_ref().take_while(|line| !line.is("END"));
            let (known, strange): (Vec<_>, Vec<_>) =
                inside.map(Line::entry).partition(|item| {
                    known.is_some_and(|(_, keys)| is_known(keys, item.key))
                });
            let object = Object::read(&word, &Fields(known), &mut pads)?;
            let word = object.is_none().then_some(&word);
            let strange = word.into_iter().chain(&strange);
            let text = |item: &Item| (item.line.number, item.line.text.to_owned());
            base.strange.extend(strange.map(text));
            base.objects.extend(object);
        }
        Ok(base)
    }
}

impl Object {
    /// An object from its first word and its entries. C++: `BaseObject::Create`.
    fn read(
        word: &Item,
        fields: &Fields,
        pads: &mut impl Iterator<Item = usize>,
    ) -> Result<Option<Self>, Mistake> {
        let building = |form| Building::read(form, fields).map(Self::Building);
        let mut pad = |form| Pad::read(form, fields, pads.next()).map(Self::Pad);
        Ok(Some(match &*word.key.to_ascii_uppercase() {
            "BLOCK" => building(Form::Block)?,
            "HANGAR" => building(Form::Barn)?,
            "HANGAR2" => building(Form::Gable(fields.number("ROOFH")?))?,
            "HANGAR3" => building(Form::Barrel)?,
            "TANK" => {
                building(Form::Tank(fields.count("NSTEP")?.unwrap_or(12).max(3)))?
            }
            "LPAD1" => pad(PadForm::Octagon)?,
            "LPAD2" => pad(PadForm::Square)?,
            "LPAD2A" => pad(PadForm::Target)?,
            "RUNWAY" => Self::Runway(Runway::read(fields)?),
            "RUNWAYLIGHTS" => Self::RunwayLights(RunwayLights::read(fields)?),
            "BEACONARRAY" => Self::BeaconRow(BeaconRow::read(fields)?),
            "TRAIN1" => Self::Train(Train::monorail(fields)?),
            "TRAIN2" => Self::Train(Train::suspended(fields)?),
            "SOLARPLANT" => Self::Panels(Panels::read(fields)?),
            "MESH" => return Ok(Scenery::read(fields)?.map(Self::Scenery)),
            _ => return Ok(None),
        }))
    }
}
// ANCHOR_END: read

impl Pad {
    fn read(
        form: PadForm,
        fields: &Fields,
        number: Option<usize>,
    ) -> Result<Self, Mistake> {
        Ok(Self {
            stand: Stand::read(fields)?,
            form,
            number: number.unwrap_or_default(),
            frequency: fields.number("NAV")?,
            picture: fields.skin("TEX").map(|skin| skin.picture),
        })
    }
}

impl Runway {
    fn read(fields: &Fields) -> Result<Self, Mistake> {
        let pieces = fields.count("NRWSEG")?.unwrap_or(0);
        let piece = |index: u32| {
            // Until a line says more, only the first piece is there, as long as the
            // runway.
            let piece = fields.numbers(&format!("RWSEG{}", index + 1))?;
            let is_first = index == 0;
            let whole = [f64::from(u8::from(is_first)) * 4.0, f64::from(is_first)];
            let usual = [whole[0], whole[1], 0.0, 0.5, 0.0, 10.0];
            let [steps, length, left, right, top, bottom] = piece.unwrap_or(usual);
            Ok(RunwayPiece {
                count: count(steps),
                length,
                part: [[left, right], [top, bottom]],
            })
        };
        Ok(Self {
            ends: fields.ends()?,
            width: fields.number("WIDTH")?.unwrap_or(20.0),
            frequencies: [fields.number("ILS1")?, fields.number("ILS2")?],
            picture: fields.skin("RWTEX").map(|skin| skin.picture),
            pieces: (0..pieces).map(piece).collect::<Result<_, _>>()?,
        })
    }
}

// ANCHOR: files
/// The folders below `Config` with the files of a body's bases at a date. The file of the
/// body has a list of them. Without one, it is `<Body>/Base`. C++: `Planet::ScanBases`.
fn folders(config: &Config, body: &str, date: f64) -> Vec<String> {
    let Some(list) = config.list("SURFBASE") else {
        return vec![format!("{body}/Base")];
    };
    let entries = list.iter().map(|line| line.entry());
    let folders = entries.filter(|entry| entry.is("DIR"));
    folders
        .filter_map(|entry| folder(entry.value, date).map(str::to_owned))
        .collect()
}

/// The folder in `Earth\1969Base PERIOD - 40222`, if it belongs to this date.
// DIVERGES: a folder with the word `CONTEXT` never counts, because the port does not read
// the entry `Context` of a scenario.
fn folder(value: &str, date: f64) -> Option<&str> {
    let mut words = value.split_ascii_whitespace();
    let is_in_period = words.any(|word| word == "PERIOD").then(|| {
        let mut limit = |usual| {
            let limit = words.next().and_then(|word| word.parse().ok());
            limit.unwrap_or(usual)
        };
        (limit(f64::MIN)..=limit(f64::MAX)).contains(&date)
    });
    let end = value.find("PERIOD").unwrap_or(value.len());
    (is_in_period.unwrap_or(true) && !value.contains("CONTEXT"))
        .then(|| value[..end].trim())
}

/// All bases of a body at a date. What is wrong with a file does not disturb the others.
/// The list can also have bases without a file, such as `Tranquility: 23.47 0.67`.
pub fn bases(
    orbiter: &Installation,
    body: &str,
    date: f64,
) -> Result<Vec<Result<Base, FileError>>, FileError> {
    let own = orbiter.read(&format!("Config/{body}.cfg"))?;
    let config = Config::parse(&own.text);
    let list = config.list("SURFBASE").into_iter().flatten().copied();
    let bare = list.filter_map(|line| {
        let (name, value) = line.text.split_once(':')?;
        let key = name.trim();
        let location = Item { line, key, value }.numbers();
        let base = location.map(|location| Base::bare(key, location));
        Some(base.map_err(|mistake| own.wrong(mistake)))
    });
    let folders = folders(&config, body, date);
    let files = folders.iter().flat_map(|folder| {
        let names = orbiter.names(&format!("Config/{folder}"), "cfg");
        names
            .into_iter()
            .map(move |name| format!("Config/{folder}/{name}"))
    });
    let read = |path: String| {
        let file = orbiter.read(&path)?;
        // The folder of the Moon has files of another kind, too.
        if !file.text.trim_start().starts_with("BASE-V2.0") {
            return Ok(None);
        }
        let base = Base::read(&file.text);
        base.map(Some).map_err(|mistake| file.wrong(mistake))
    };
    let files = files.filter_map(|path| read(path).transpose());
    // Of several bases with the same name, the first one counts. C++: `Planet::AddBase`.
    let mut names = BTreeSet::new();
    let is_new = |base: &Result<Base, _>| match base {
        Ok(base) => names.insert(base.name.to_ascii_lowercase()),
        Err(_) => true,
    };
    Ok(bare.chain(files).filter(is_new).collect())
}
// ANCHOR_END: files

// ANCHOR: berth
impl Base {
    /// The place of its center on a body with this radius.
    pub fn place(&self, radius: f64) -> Place {
        let [longitude, latitude] = self.location.map(f64::to_radians);
        Place {
            longitude,
            latitude,
            radius,
        }
    }

    /// Its pads, in the order of their numbers.
    pub fn pads(&self) -> impl Iterator<Item = &Pad> {
        self.objects.iter().filter_map(|object| match object {
            Object::Pad(pad) => Some(pad),
            _ => None,
        })
    }

    /// The longitude and the latitude of a pad, in degrees. For a number that no pad
    /// has it is the center of the base. C++: `Base::Pad_EquPos`.
    pub fn berth(&self, number: usize, radius: f64) -> [f64; 2] {
        let site = Site {
            center: self.location,
            radius,
        };
        let pad = self.pads().find(|pad| pad.number == number);
        pad.map_or(self.location, |pad| {
            let place = site.below(pad.stand.place);
            [place.longitude, place.latitude].map(f64::to_degrees)
        })
    }
}
// ANCHOR_END: berth

#[cfg(test)]
mod tests;
