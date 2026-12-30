//! Tests of the panels and of the cockpit of the Shuttle-A.
//!
//! New: the original has no tests.

use bevy::prelude::App;
use orbiter_core::ball::{Aim, Yardstick};
use orbiter_core::ships::shuttle_a::shuttle_a;

use super::*;
use crate::advance;
use crate::panels::tests::{at, click, read, ship_of, toward};
use crate::panels::{BallSettings, Dashboard, Panels, hold, refresh, release, touch};

/// The position of a dial, from the left end.
const DIALS_AT: [(Reading, f64, f64); 2] =
    [(Reading::Yardstick, 776.0, 5.0), (Reading::Aim, 858.0, 3.0)];

#[test]
fn a_dial_has_two_sides_and_two_ends() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    for (reading, x, last) in DIALS_AT {
        let mut turn = |way: f64| {
            for _ in 0..7 {
                assert!(click(&mut app, ship, &panels[0], x + 9.0 * way, 301.0));
            }
            read(&app, ship, reading)
        };
        assert_eq!([turn(1.0), turn(-1.0)], [last, 0.0]);
    }
    assert!(click(&mut app, ship, &panels[0], 785.0, 301.0));
    let settings = app.world().get::<BallSettings>(ship).expect("a ball");
    assert_eq!(settings.yardstick, Yardstick::Equator);
    assert_eq!(settings.aim, Aim::Nothing);
}

// ANCHOR: test_repeat
#[test]
fn a_held_button_counts_faster_and_faster() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    let console = &panels[0].console;
    let pitch = |app: &App| {
        let settings = app.world().get::<BallSettings>(ship).expect("a ball");
        settings.offsets.map(|offset| offset.pitch.to_degrees())
    };
    let up = at(816.0, 348.0);
    assert!(touch(app.world_mut(), ship, console, up));
    let mut seconds: f64 = 0.0;
    let mut times = vec![0.0];
    while times.len() < 8 {
        hold(app.world_mut(), ship, up, 0.001);
        seconds += 0.001;
        if pitch(&app)[0] > times.len() as f64 + 0.5 {
            times.push(seconds);
        }
    }
    let pauses: Vec<_> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!((pauses[0] - 0.27).abs() < 0.0015, "{pauses:?}");
    for pair in pauses.windows(2) {
        assert!((pair[1] / pair[0] - 0.9).abs() < 0.01, "{pauses:?}");
    }
    release(app.world_mut(), ship);
    hold(app.world_mut(), ship, up, 10.0);
    let [first, second] = pitch(&app);
    assert!((first - 8.0).abs() < 1e-9 && second == 0.0, "{first}");

    // Down is for the aim, and the button beside brings only that back to zero.
    assert!(click(&mut app, ship, &panels[0], 751.0, 364.0));
    assert!(click(&mut app, ship, &panels[0], 816.0, 364.0));
    assert!((pitch(&app)[1] - 359.0).abs() < 1e-9);
    assert!(click(&mut app, ship, &panels[0], 773.0, 350.0));
    assert_eq!(pitch(&app)[1], 0.0);
    assert!(pitch(&app)[0] > 7.9);
}
// ANCHOR_END: test_repeat

#[test]
fn a_hand_between_two_switches_turns_both_pods() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    let console = &panels[0].console;
    let tilts = |app: &App| {
        [0, 1].map(|pod| read(app, ship, Reading::Engine(Lever::Tilt(None), pod)))
    };
    // The button "Hover".
    assert!(click(&mut app, ship, &panels[0], 421.0, 356.0));
    advance(app.world_mut(), 40.0);
    assert_eq!(tilts(&app), [0.5; 2]);
    let mut press = |x: f64, y: f64| {
        let before = tilts(&app);
        assert!(touch(app.world_mut(), ship, console, at(x, y)));
        for _ in 0..10 {
            hold(app.world_mut(), ship, at(x, y), 0.1);
            advance(app.world_mut(), 0.1);
        }
        let pushed =
            [0, 1].map(|pod| read(&app, ship, Reading::Push(Lever::Tilt(Some(pod)))));
        release(app.world_mut(), ship);
        // The pods follow what was asked for.
        advance(app.world_mut(), 20.0);
        let after = tilts(&app);
        let ways = [0, 1].map(|pod| (after[pod] - before[pod]).signum());
        let moved = [0, 1].map(|pod| after[pod] != before[pod]);
        (pushed, ways, moved)
    };
    // The way of a pod that stays is +0, and its sign is 1.
    let (pushed, _, moved) = press(470.0, 362.0);
    assert_eq!((pushed, moved), ([-1.0, 0.0], [true, false]));
    let (pushed, ways, moved) = press(486.0, 350.0);
    assert_eq!((pushed, ways, moved), ([1.0; 2], [1.0; 2], [true; 2]));
    let (pushed, _, moved) = press(503.0, 362.0);
    assert_eq!((pushed, moved), ([0.0, -1.0], [false, true]));
}

#[test]
fn a_lamp_shines_until_the_pods_are_there() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    let lamps =
        |app: &App| [0, 90, 180].map(|angle| read(app, ship, Reading::Turning(angle)));
    let mut go = |x: f64| {
        assert!(click(&mut app, ship, &panels[0], x, 356.0));
        let begins = lamps(&app);
        advance(app.world_mut(), 40.0);
        let state = read(&app, ship, Reading::Engine(Lever::Tilt(None), 1));
        (begins, lamps(&app), state)
    };
    go(398.0);
    assert_eq!(go(421.0), ([0.0, 1.0, 0.0], [0.0; 3], 0.5));
    assert_eq!(go(444.0), ([0.0, 0.0, 1.0], [0.0; 3], 1.0));
    // Nothing shines if they are there already.
    assert_eq!(go(444.0), ([0.0; 3], [0.0; 3], 1.0));
}

#[test]
fn the_buttons_for_cargo_wait_for_the_safety() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    let overhead = &panels[1];
    let armed = Reading::On(Toggle::Clamps);
    assert_eq!(read(&app, ship, armed), -1.0);
    // There is no cargo: all holds are open.
    assert_eq!(read(&app, ship, Reading::Hold(0)), 2.0);
    for (y, expected) in [(120.0, 1.0), (100.0, -1.0)] {
        assert!(click(&mut app, ship, overhead, 861.0, y));
        assert_eq!(read(&app, ship, armed), expected);
    }
    // Up is closed for a door, and down for the legs.
    for (x, y, device, expected) in [
        (541.0, 70.0, Device::OuterLock, 1.0),
        (541.0, 50.0, Device::OuterLock, -1.0),
        (593.0, 70.0, Device::InnerLock, 1.0),
        (541.0, 164.0, Device::NoseCone, 1.0),
        (593.0, 164.0, Device::Gear, -1.0),
        (593.0, 144.0, Device::Gear, 1.0),
    ] {
        assert!(click(&mut app, ship, overhead, x, y));
        assert_eq!(
            read(&app, ship, Reading::Put(device)),
            expected,
            "{device:?}"
        );
    }
}

// ANCHOR: test_reach
/// From the seat, the pilot sees the front of every area, and nothing before it.
#[test]
fn a_pilot_reaches_everything_in_the_cockpit() {
    let room = room();
    let eyes = room.chairs[0].eyes;
    for (number, element) in room.console.elements.iter().enumerate() {
        for (area, act) in &element.touch {
            let ray = toward(&room, area, 0.5);
            let (found, _) = room.console.nearest(ray).expect("something");
            assert_eq!(found, number, "{act:?}");
            assert!((area.corner - eyes).dot(area.right.cross(area.down)) < 0.0);
            // An arm is long enough.
            assert!(area.corner.distance(eyes) < 1.0, "{act:?}");
            let ends = [0.05, 0.95].map(|height| toward(&room, area, height));
            assert!(ends.iter().all(|ray| area.hit(*ray).is_some()));
        }
    }
    // Everything on the panels is in the cockpit, too, except what belongs to the ball,
    // the buttons for the head-up display, and single pods.
    let acts = |console: &Console| {
        let touch = console.elements.iter().flat_map(|element| &element.touch);
        touch.map(|(_, act)| *act).collect::<Vec<_>>()
    };
    let here = acts(&room.console);
    let missing = panels().into_iter().flat_map(|panel| acts(&panel.console));
    let missing = missing.filter(|act| match act {
        Act::Pull(Grip { lever, engine, .. }) => !here.iter().any(|other| {
            matches!(other, Act::Pull(grip) if (grip.lever, grip.engine) == (*lever, *engine))
        }),
        act => !here.contains(act),
    });
    for act in missing {
        let is_known = match act {
            Act::Order(order) | Act::Repeat(order) => matches!(
                order,
                Order::Next(Dial::Yardstick | Dial::Aim)
                    | Order::Previous(Dial::Yardstick | Dial::Aim)
                    | Order::Shift(..)
                    | Order::NoOffset
                    | Order::Put(Toggle::AimOffset | Toggle::AngleRates, _)
                    | Order::HeadUp(_)
                    | Order::HeadUpOff
            ),
            Act::Hold(Control::Raise(lever) | Control::Lower(lever)) => {
                matches!(lever, Lever::Tilt(Some(_)))
            }
            _ => false,
        };
        assert!(is_known, "{act:?}");
    }
}
// ANCHOR_END: test_reach

/// No word is longer than its place.
#[test]
fn everything_is_written_on_its_sheet() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    app.world_mut()
        .get_mut::<BallSettings>(ship)
        .expect("a ball")
        .yardstick = Yardstick::Receiver(1);
    for order in PROGRAMS.map(Order::Autopilot) {
        crate::orders::obey(app.world_mut(), ship, order);
        refresh(app.world_mut(), ship);
        let world = app.world();
        let cockpit = crate::displays::Cockpit { world, ship };
        let dials = cockpit.dials();
        let consoles = panels.iter().map(|panel| panel.console.clone());
        for sheet in consoles.chain([room().console]).flat_map(|it| it.sheets) {
            let sketch = cockpit.write(sheet.text, &dials);
            let edge = 0.6;
            for point in sketch.strokes().flat_map(|(_, points)| points) {
                let is_there = point.cmpge(DVec2::splat(-edge)).all()
                    && point.cmple(sheet.size + edge).all();
                assert!(is_there, "{point} on {:?}", sheet.text);
            }
        }
    }
    assert!(app.world().get::<Dashboard>(ship).is_some());
    assert!(app.world().get::<Panels>(ship).is_some());
}
