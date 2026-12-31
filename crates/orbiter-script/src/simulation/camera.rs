//! The camera for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::{Entity, World};
use mlua::{Error, Table};
use orbiter_core::camera::{
    Aperture, GroundObserver, Heading, Preset, Setting, Tied, TrackMode, Tracker,
};
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_sim::air::Terrain;
use orbiter_sim::displays::Cockpit;

use super::bodies::{Which, bodies};
use crate::asking::handle_in;
use crate::functions::Functions;
use crate::interpreter::{see_world, with_world};
use crate::requests::{Interior, Lens, Request, Requests};
use crate::values::{Handle, Vector};

fn lens(world: &World) -> Lens {
    world.get_resource().copied().unwrap_or_default()
}

/// Writes down what the camera shall do.
fn want(world: &mut World, request: Request) {
    if let Some(mut requests) = world.get_resource_mut::<Requests>() {
        requests.add(request);
    }
}

// ANCHOR: mode
/// The names of the modes in a script. C++: `CameraMode_Track::Init`.
const MODES: [(&str, TrackMode); 5] = [
    ("relative", TrackMode::TargetRelative),
    ("absdir", TrackMode::AbsoluteDirection),
    ("global", TrackMode::GlobalFrame),
    ("targettoref", TrackMode::TargetTo),
    ("targetfromref", TrackMode::TargetFrom),
];

/// Reads the table that describes a view:
/// `{mode='track', trackmode='global', reldist=25, phi=3.1, tht=-0.5}`.
/// The angles are in radians, and only a place on the ground is in degrees.
fn setting(world: &World, view: &Table) -> mlua::Result<Setting> {
    let Lens {
        target, aperture, ..
    } = lens(world);
    let it = |ship| Cockpit { world, ship };
    let mut setting = Setting {
        target: target.map(|target| it(target).name(target).to_owned()),
        external: true,
        tracker: Tracker::default(),
        mode: Tied::Track(TrackMode::TargetRelative, None),
        aperture: Aperture::new(aperture),
    };
    let number = |name: &str| view.get::<Option<f64>>(name);
    let heading = number("phi")?.zip(number("tht")?);
    let heading = heading.map(|(azimuth, elevation)| Heading { azimuth, elevation });
    let mode: String = view.get("mode")?;
    let reference: Option<String> = view.get("ref")?;
    if mode.eq_ignore_ascii_case("ground") {
        let name =
            reference.ok_or_else(|| Error::runtime("the field ref is missing"))?;
        let mut observer = GroundObserver {
            longitude: view.get::<f64>("lng")?.to_radians(),
            latitude: view.get::<f64>("lat")?.to_radians(),
            altitude: view.get("alt")?,
            heading,
        };
        if number("alt_above_ground")? == Some(0.0) {
            observer.altitude -= ground_below(world, &name, &observer).unwrap_or(0.0);
        }
        setting.mode = Tied::Ground(name, observer);
    } else if mode.eq_ignore_ascii_case("track") {
        let wanted: String = view.get("trackmode")?;
        let mut modes = MODES.into_iter();
        let mode = modes.find(|(name, _)| name.eq_ignore_ascii_case(&wanted));
        let (_, mode) =
            mode.ok_or_else(|| Error::runtime(format!("no trackmode {wanted}")))?;
        setting.tracker =
            Tracker::new(view.get("reldist")?, heading.unwrap_or_default());
        setting.mode = Tied::Track(mode, reference);
    } else {
        setting.external = false;
    }
    Ok(setting)
}

/// The height of the ground below somebody who looks from there.
fn ground_below(world: &World, body: &str, observer: &GroundObserver) -> Option<f64> {
    let body = Which::Name(body.to_owned()).find(world, &bodies(world))?;
    let place = Place {
        longitude: observer.longitude,
        latitude: observer.latitude,
        radius: Cockpit { world, ship: body }.radius(body)?,
    };
    Some(world.get::<Terrain>(body)?.0.height(place))
}
// ANCHOR_END: mode

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("set_cameramode", |lua, view: Table| {
        with_world(lua, |world| {
            let preset = Preset(setting(world, &view)?);
            want(world, Request::View(Box::new(preset)));
            Ok(())
        })?
    })?;
    oapi.add("get_cameratarget", |lua, ()| {
        let target = see_world(lua, |world| lens(world).target)?;
        handle_in(lua, target)
    })?;
    oapi.add(
        "set_cameratarget",
        |lua, (target, mode): (Handle, Option<u8>)| {
            let target: Entity = target.try_into()?;
            let from_outside = match mode {
                Some(0) => Some(false),
                Some(1) => Some(true),
                _ => None,
            };
            with_world(lua, |world| {
                // The next question about it must have the right answer.
                if let Some(mut lens) = world.get_resource_mut::<Lens>() {
                    lens.target = Some(target);
                }
                want(
                    world,
                    Request::LookAt {
                        target,
                        from_outside,
                    },
                );
            })
        },
    )?;
    oapi.add("get_cameraaperture", |lua, ()| {
        see_world(lua, |world| lens(world).aperture)
    })?;
    oapi.add("set_cameraaperture", |lua, aperture: f64| {
        with_world(lua, |world| {
            if let Some(mut lens) = world.get_resource_mut::<Lens>() {
                lens.aperture = aperture;
            }
            want(world, Request::Aperture(aperture));
        })
    })?;
    oapi.add("cockpit_mode", |lua, ()| {
        see_world(lua, |world| match lens(world).interior {
            Interior::Glass => 1,
            Interior::Panel => 2,
            Interior::Room => 3,
        })
    })?;
    oapi.add("get_viewport_size", |lua, ()| {
        let [width, height] = see_world(lua, |world| lens(world).size)?;
        // The last one are the bits of a pixel.
        lua.create_table_from([("w", width), ("h", height), ("bpp", 32)])
    })?;
    type Part = fn(Lens) -> DVec3;
    let vectors: [(&str, Part); 2] = [
        ("get_cameraglobalpos", |lens| lens.position),
        ("get_cameraglobaldir", |lens| lens.direction),
    ];
    for (name, question) in vectors {
        oapi.add(name, move |lua, ()| {
            see_world(lua, |world| Vector(question(lens(world))))
        })?;
    }
    Ok(())
}
