//! The built-in catalogue has the numbers of the original's configuration files.

use std::path::Path;

use orbiter_core::bodies::BODIES;
use orbiter_core::files::Installation;
use orbiter_core::system::System;
use orbiter_golden::assert_close;

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_catalogue_matches_the_configuration_files() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let system = System::read(&Installation::new(data), "Sol")
        .unwrap_or_else(|error| panic!("{error}"));
    for ours in BODIES {
        let body = &system.bodies[system.index(ours.name).expect(ours.name)];
        assert_close(ours.mass, body.mass, 1e-15);
        assert_close(ours.radius, body.radius, 1e-15);
        // The catalogue has 0 for a body that does not turn.
        let period = Some(body.spin.period).filter(|period| period.is_finite());
        assert_close(ours.rotation, period.unwrap_or(0.0), 1e-15);
    }
}
