//! Sound that is on its way: what a ship has sent out, and when it arrives.
//!
//! New: in the original one hears everything at once.

use std::collections::VecDeque;

use glam::DVec3;

// ANCHOR: puff
/// What a ship sends out at one moment. It spreads as a ball around the place where the
/// ship was, and does not follow it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff<T> {
    /// When it left the ship, in seconds.
    pub time: f64,
    /// Where the ship was, in axes in which the air rests.
    pub position: DVec3,
    /// How fast the ship was, in the same axes.
    pub velocity: DVec3,
    /// How fast the sound travels, in m/s.
    pub speed: f64,
    /// What there is to hear.
    pub content: T,
}

/// The puffs of a ship that have not been heard yet, the oldest one first.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail<T> {
    puffs: VecDeque<Puff<T>>,
}

/// The puff that somebody hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival<'a, T> {
    /// What it was.
    pub puff: &'a Puff<T>,
    /// How far away the ship was when it sent it, in meters.
    pub distance: f64,
    /// By how much its pitch is higher or lower.
    pub pitch: f64,
    /// Whether the ship has overtaken its own sound, and everything arrives at once.
    pub is_boom: bool,
}
// ANCHOR_END: puff

// ANCHOR: arrival
impl<T> Puff<T> {
    /// The same puff with something else in it.
    pub fn with<U>(self, content: U) -> Puff<U> {
        let Self {
            time,
            position,
            velocity,
            speed,
            ..
        } = self;
        Puff {
            time,
            position,
            velocity,
            speed,
            content,
        }
    }

    /// Whether it has reached a place.
    pub fn has_arrived(&self, now: f64, place: DVec3) -> bool {
        self.position.distance(place) <= (now - self.time) * self.speed
    }

    /// What somebody hears of it who moves with a velocity.
    pub fn heard_at(&self, place: DVec3, velocity: DVec3) -> Arrival<'_, T> {
        let way = place - self.position;
        Arrival {
            puff: self,
            distance: way.length(),
            pitch: pitch(way, self.velocity, velocity, self.speed),
            is_boom: false,
        }
    }
}
// ANCHOR_END: arrival

impl<T> Default for Trail<T> {
    fn default() -> Self {
        Self {
            puffs: VecDeque::new(),
        }
    }
}

// ANCHOR: trail
impl<T> Trail<T> {
    /// After this time a sound that nobody has heard is forgotten, in seconds. It has come
    /// about 40 kilometers far.
    pub const LONGEST: f64 = 120.0;
    /// Between two puffs there is at least so much time.
    const SHORTEST: f64 = 0.01;

    /// Sends a puff.
    pub fn send(&mut self, puff: Puff<T>) {
        if let Some(last) = self.puffs.back()
            && puff.time < last.time + Self::SHORTEST
        {
            // Two pictures in the same moment, or somebody has set the clock back.
            if puff.time >= last.time {
                return;
            }
            self.puffs.clear();
        }
        let is_old = |old: &Puff<T>| puff.time - old.time > Self::LONGEST;
        while self.puffs.front().is_some_and(is_old) {
            self.puffs.pop_front();
        }
        self.puffs.push_back(puff);
    }

    /// What somebody hears at a time and a place, who moves with a velocity. It is the
    /// newest puff that has reached this place. Older ones will never be heard after
    /// it.
    pub fn hear(
        &mut self,
        now: f64,
        place: DVec3,
        velocity: DVec3,
    ) -> Option<Arrival<'_, T>> {
        let has_arrived = |puff: &Puff<T>| puff.has_arrived(now, place);
        let newest = self.puffs.iter().rposition(has_arrived)?;
        let was_overtaken = self.puffs.drain(..newest).any(|puff| !has_arrived(&puff));
        let puff = self.puffs.front()?;
        Some(Arrival {
            // A listener who flies along at this speed has overtaken it, too.
            is_boom: was_overtaken && velocity.length() < puff.speed,
            ..puff.heard_at(place, velocity)
        })
    }

    /// The last puff that was sent, unless it is forgotten already.
    pub fn last(&self) -> Option<&Puff<T>> {
        self.puffs.back()
    }

    /// Forgets everything, for instance because the listener is suddenly somewhere else.
    pub fn clear(&mut self) {
        self.puffs.clear();
    }
}
// ANCHOR_END: trail

// ANCHOR: pitch
/// By how much a pitch changes on the way from a ship to a listener, if both move.
pub fn pitch(way: DVec3, ship: DVec3, listener: DVec3, speed: f64) -> f64 {
    /// Nobody can hear more than two octaves of it, and the loudspeaker should survive.
    const LIMITS: [f64; 2] = [0.25, 4.0];
    let along = way.normalize_or_zero();
    let [ship, listener] = [ship, listener].map(|velocity| velocity.dot(along));
    let gap = speed - ship;
    let [low, high] = LIMITS;
    if gap <= 0.0 {
        // The ship is faster than its sound. The film would run backwards.
        return high;
    }
    ((speed - listener) / gap).clamp(low, high)
}
// ANCHOR_END: pitch

#[cfg(test)]
mod tests {
    use super::*;

    const SPEED: f64 = 340.0;

    /// Flies along the x axis, one kilometer above somebody who stands at the origin, and
    /// notes what they hear: the time, the x of the ship then, and the arrival.
    fn pass(speed: f64, from: f64, seconds: f64) -> Vec<(f64, f64, f64, f64, bool)> {
        let velocity = DVec3::X * speed;
        let mut trail = Trail::default();
        let mut heard = Vec::new();
        for step in 0..(seconds * 50.0) as usize {
            let time = step as f64 / 50.0;
            let position = DVec3::new(from + speed * time, 1000.0, 0.0);
            trail.send(Puff {
                time,
                position,
                velocity,
                speed: SPEED,
                content: (),
            });
            if let Some(it) = trail.hear(time, DVec3::ZERO, DVec3::ZERO) {
                let sent = it.puff.time;
                heard.push((time, position.x, sent, it.pitch, it.is_boom));
            }
        }
        heard
    }

    // ANCHOR: test_slow
    #[test]
    fn a_slow_aircraft_is_heard_late_but_all_the_time() {
        let heard = pass(170.0, -3400.0, 40.0);
        assert!(heard.iter().all(|&(.., is_boom)| !is_boom));
        // The first puff comes from √(3400² + 1000²) meters away.
        let (first, ..) = heard[0];
        assert!((first - 10.42).abs() < 0.03, "{first}");
        // Every 50th of a second there is a new one, but they come faster than they
        // were sent.
        let sent: Vec<_> = heard.iter().map(|&(_, _, sent, ..)| sent).collect();
        assert!(sent.is_sorted());
        // Mach 0.5: far ahead, the pitch is twice as high, and later two thirds.
        let [(.., before, _), (.., after, _)] = [heard[0], heard[heard.len() - 1]];
        assert!((1.8..2.0).contains(&before), "{before}");
        assert!((0.66..0.7).contains(&after), "{after}");
    }
    // ANCHOR_END: test_slow

    // ANCHOR: test_fast
    #[test]
    fn a_fast_one_is_heard_when_its_cone_passes() {
        let heard = pass(680.0, -13_600.0, 40.0);
        let (time, x, sent, _, is_boom) = heard[0];
        assert!(is_boom);
        // At Mach 2 the half angle of the cone is 30 degrees, and the ship is √3 kilometers
        // ahead when it sweeps over the listener.
        assert!((x - 1732.0).abs() < 15.0, "{x} m at {time} s");
        // The first sound comes from the point where the ship flew toward the ear with
        // exactly the speed of sound: 1/√3 kilometers before the zenith. What it made
        // on the next 145 meters arrives within the same fiftieth of a second.
        let from = -13_600.0 + 680.0 * sent;
        assert!((-578.0..-577.0 + 145.0).contains(&from), "{from} m");
        assert_eq!(heard.iter().filter(|&&(.., is_boom)| is_boom).count(), 1);
    }
    // ANCHOR_END: test_fast

    #[test]
    fn a_camera_beside_a_fast_ship_hears_it_only_from_behind() {
        let velocity = DVec3::X * 680.0;
        let cases = [(50.0, 50.0), (-50.0, 50.0), (-50.0, 10.0)];
        for (offset, pictures) in cases {
            let offset = DVec3::X * offset;
            let mut trail = Trail::default();
            let mut count = 0;
            for step in 0..200 {
                let time = f64::from(step) / pictures;
                let position = velocity * time;
                trail.send(Puff {
                    time,
                    position,
                    velocity,
                    speed: SPEED,
                    content: (),
                });
                if let Some(heard) = trail.hear(time, position + offset, velocity) {
                    assert!(!heard.is_boom);
                    count += 1;
                }
            }
            assert_eq!(count > 150, offset.x < 0.0, "{offset}: {count}");
        }
    }

    #[test]
    fn who_flies_along_hears_the_true_pitch() {
        let velocity = DVec3::new(100.0, 30.0, -20.0);
        for way in [DVec3::X, DVec3::Y, DVec3::new(1.0, 2.0, 3.0)] {
            assert_eq!(pitch(way, velocity, velocity, SPEED), 1.0);
        }
        // Away with half the speed of sound: two thirds, and toward a wall: twice.
        let ship = DVec3::X * 170.0;
        let [away, toward] =
            [-DVec3::X, DVec3::X].map(|way| pitch(way, ship, DVec3::ZERO, SPEED));
        assert_eq!([away, toward], [2.0 / 3.0, 2.0]);
    }

    #[test]
    fn a_clock_that_is_set_back_does_not_block_it() {
        let puff = |time| Puff {
            time,
            position: DVec3::ZERO,
            velocity: DVec3::ZERO,
            speed: SPEED,
            content: time,
        };
        let mut trail = Trail::default();
        for time in [100.0, 100.001, 5.0, 5.1] {
            trail.send(puff(time));
        }
        let heard = trail.hear(5.1, DVec3::ZERO, DVec3::ZERO);
        assert_eq!(heard.map(|it| it.puff.content), Some(5.1));
        // And what is too old is forgotten.
        trail.send(puff(126.0));
        assert_eq!(trail.puffs.len(), 1);
    }
}
