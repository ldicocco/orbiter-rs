//! The Docking mode of a display.
//!
//! Port of: Src/Orbiter/MfdDocking.cpp
//! Not ported: a target whose name is typed
//!
//! What it shows is decided in [`orbiter_core::mfd::docking`].

use bevy::prelude::*;

use orbiter_core::mfd::Button;
use orbiter_core::mfd::docking::{Facts, View, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument};
use crate::docking::Guide;
use crate::hud::HeadUp;

// ANCHOR: mode
/// The Docking MFD. C++: `Instrument_Docking`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DockingMode {
    /// The number of the own port, beginning with 0.
    port: usize,
    guide: Guide,
    is_fine: bool,
}

impl DockingMode {
    /// The own port, and how many there are.
    fn port(&self, cockpit: Cockpit) -> Option<(Entity, usize)> {
        let ports: Vec<_> = cockpit.ports(cockpit.ship).collect();
        let port = ports.get(self.port).or(ports.first())?;
        Some((*port, ports.len()))
    }

    /// What is known about the target.
    fn view(
        cockpit: Cockpit,
        own: Entity,
        ship: Entity,
        port: Option<Entity>,
    ) -> Option<View> {
        if let Some(port) = port {
            return cockpit.approach(own, port).map(View::Port);
        }
        let way = cockpit.motion(ship, cockpit.ship)?;
        let distance = way.position.length();
        Some(View::Center {
            distance,
            closing: -way.velocity.dot(way.position) / distance,
        })
    }
}
// ANCHOR_END: mode

impl Instrument for DockingMode {
    fn about(&self) -> About {
        About {
            name: "Docking",
            kind: "Docking",
            key: 'D',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 6] = [
            Button::new("DCK", 'D', ["Select docking port", ""]),
            Button::new("NAV", 'N', ["NAV receiver", "select"]),
            Button::new("VIS", 'V', ["Visual acquisition", "mode"]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("SCL", 'S', ["Toggle coarse/fine", "scales"]),
            Button::new("HUD", 'H', ["Copy data to HUD", ""]),
        ];
        &BUTTONS
    }

    // ANCHOR: draw
    /// Who has chosen a ship means its nearest port, and from then on this one.
    // DIVERGES: in the original the pilot chooses the port, too.
    fn observe(&mut self, cockpit: Cockpit) {
        if let Guide::Ship(ship) = self.guide
            && let Some((own, _)) = self.port(cockpit)
            && let Some((port, _)) = cockpit.nearest_port(own, [ship])
        {
            self.guide = Guide::Port(port);
        }
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let port = self.port(cockpit);
        let goal = port.and_then(|(own, _)| self.guide.goal(cockpit, Some(own)));
        let target = goal.as_ref().zip(port).and_then(|(goal, (own, _))| {
            let view = Self::view(cockpit, own, goal.ship, goal.port)?;
            Some((&*goal.name, goal.source, view))
        });
        draw(&Facts {
            port: port.map(|(_, count)| (self.port % count + 1, count)),
            receiver: self.guide.receiver(cockpit),
            target,
            is_docked: port.is_some_and(|(own, _)| cockpit.docked_to(own).is_some()),
            is_fine: self.is_fine,
        })
    }
    // ANCHOR_END: draw

    /// C++: `Instrument_Docking::KeyBuffered`.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        match key {
            'D' => match self.port(cockpit) {
                Some((_, count)) => self.port = (self.port + 1) % count,
                None => return Answer::Ignored,
            },
            'N' => self.guide = self.guide.next_receiver(cockpit),
            'V' => self.guide = Guide::Sight,
            'T' => return Answer::Ask("TARGET", cockpit.ships()),
            'S' => self.is_fine = !self.is_fine,
            'H' => world.resource_mut::<HeadUp>().show_way(self.guide),

            _ => return Answer::Ignored,
        }
        Answer::Done
    }

    fn choose(&mut self, _key: char, choice: Entity) {
        self.guide = Guide::Ship(choice);
    }

    /// C++: `Instrument_Docking::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        let number = |key| notes.get(key)?.trim().parse::<usize>().ok();
        self.is_fine = number("SCALE") == Some(1);
        self.guide = if notes.get("VIS").is_some() {
            Guide::Sight
        } else if let Some(target) = notes.get("TARGET") {
            // The name can have the number of a port behind it.
            let name = target.split_whitespace().next().unwrap_or_default();
            find(name).map(Guide::Ship).unwrap_or_default()
        } else {
            Guide::Receiver(number("NAV").unwrap_or(0))
        };
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::radio::Channel;
    use orbiter_core::ships::shuttle_pb;
    use orbiter_core::sketch::Mark;

    use super::*;
    use crate::docking::tests::{before, glider};
    use crate::radio::{Beacon, Receivers, Transponder};

    fn shows(mode: &DockingMode, world: &World, ship: Entity, text: &str) -> bool {
        mode.draw(Cockpit { world, ship }).marks().any(
            |(_, mark)| matches!(mark, Mark::Words(words) if words.text.contains(text)),
        )
    }

    // ANCHOR: test_guides
    #[test]
    fn every_guide_leads_to_the_port() {
        let (mut app, _, target) = glider();
        let place = DVec3::new(0.0, 0.0, 60.0);
        let ship = before(&mut app, &shuttle_pb(), target, place, DVec3::ZERO);
        let world = app.world_mut();
        let port = Cockpit { world, ship }
            .ports(target)
            .next()
            .expect("a port");
        let mut mode = DockingMode::default();
        // Nobody has changed a channel yet, and so both ships use the lowest one.
        assert!(shows(&mode, world, ship, "XPDR GL-01"));

        // The radio beam of the port.
        let channel = Channel::new(588).expect("it exists");
        let range = 20e3;
        world.entity_mut(port).insert(Beacon { channel, range });
        world.get_mut::<Receivers>(ship).expect("radios").0[0] = channel;
        assert!(shows(&mode, world, ship, "IDS D-01 GL-01"));

        // The other receiver still hears the transponder, until this is silent.
        assert_eq!(mode.press('N', world, ship), Answer::Done);
        assert!(shows(&mode, world, ship, "XPDR GL-01"));
        world.entity_mut(target).remove::<Transponder>();
        assert!(shows(&mode, world, ship, "NO SIGNAL"));

        // The eyes of the pilot.
        assert_eq!(mode.press('V', world, ship), Answer::Done);
        assert!(shows(&mode, world, ship, "D-01 GL-01"));

        // The list of all ships.
        let Answer::Ask(_, ships) = mode.press('T', world, ship) else {
            panic!("it asks for a ship");
        };
        assert_eq!(ships, [target]);
        mode.choose('T', target);
        mode.observe(Cockpit { world, ship });
        assert_eq!(mode.guide, Guide::Port(port));

        assert_eq!(mode.press('H', world, ship), Answer::Done);
        assert_eq!(world.resource::<HeadUp>().guide, Guide::Port(port));
    }
    // ANCHOR_END: test_guides
}
