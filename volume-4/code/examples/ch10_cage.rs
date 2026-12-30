// harness: run
//! Chapter 10: a guest in a cage. A small autopilot in WebAssembly, and three guests that
//! do not behave.

use std::error::Error;

use wasmi::{Config, Engine, Linker, Module, Store, TypedFunc};

// ANCHOR: guest
/// The autopilot, as a text. Usually a compiler writes this, from Rust, C or another
/// language. It gets what it may know as numbers, and it answers with a number: how much
/// to turn the ship, from −1 to 1.
const AUTOPILOT: &str = r#"
(module
  (func (export "steer") (param $wanted f64) (param $rate f64) (result f64)
    ;; (wanted - rate) / 0.01, between -1 and 1
    (f64.max (f64.const -1)
      (f64.min (f64.const 1)
        (f64.div
          (f64.sub (local.get $wanted) (local.get $rate))
          (f64.const 0.01))))))
"#;
// ANCHOR_END: guest

/// It never comes back.
const SLEEPER: &str = r#"
(module
  (func (export "steer") (param f64 f64) (result f64)
    (loop $forever (br $forever))
    (f64.const 0)))
"#;

/// It wants to read a file.
const THIEF: &str = r#"
(module
  (import "files" "read" (func $read (param i32) (result i32)))
  (func (export "steer") (param f64 f64) (result f64)
    (f64.convert_i32_s (call $read (i32.const 0)))))
"#;

/// It has a page of memory, 65536 bytes, and looks behind its end.
const BURGLAR: &str = r#"
(module
  (memory 1)
  (func (export "steer") (param f64 f64) (result f64)
    (f64.load (i32.const 70000))))
"#;

// ANCHOR: cage
/// What a guest may use up in one call. Nearly every instruction costs one unit.
const FUEL: u64 = 10_000;

/// A guest that has been checked and is ready.
struct Guest {
    store: Store<()>,
    steer: TypedFunc<(f64, f64), f64>,
}

impl Guest {
    fn new(text: &str) -> Result<Self, wasmi::Error> {
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, text)?;
        let mut store = Store::new(&engine, ());
        // The list of everything that a guest can ask for. It is empty.
        let offers = Linker::new(&engine);
        let guest = offers.instantiate_and_start(&mut store, &module)?;
        let steer = guest.get_typed_func(&store, "steer")?;
        Ok(Self { store, steer })
    }

    /// Asks the guest once. The second answer is what this has cost.
    fn ask(&mut self, wanted: f64, rate: f64) -> Result<(f64, u64), wasmi::Error> {
        self.store.set_fuel(FUEL)?;
        let answer = self.steer.call(&mut self.store, (wanted, rate))?;
        Ok((answer, FUEL - self.store.get_fuel()?))
    }
}
// ANCHOR_END: cage

fn main() -> Result<(), Box<dyn Error>> {
    // ANCHOR: fly
    // A ship that the guest turns: at full strength 0.02 rad/s faster in every second.
    let mut autopilot = Guest::new(AUTOPILOT)?;
    let mut rate = 0.0;
    println!("time    rate  answer  fuel");
    for tenth in 0..=30 {
        let (answer, fuel) = autopilot.ask(0.03, rate)?;
        if tenth % 5 == 0 {
            let time = f64::from(tenth) / 10.0;
            println!("{time:4.1} {rate:7.4} {answer:7.3} {fuel:5}");
        }
        rate += 0.02 * answer * 0.1;
    }
    // ANCHOR_END: fly

    println!();
    for (name, text) in [("sleeper", SLEEPER), ("thief", THIEF), ("burglar", BURGLAR)] {
        let end = Guest::new(text).and_then(|mut guest| guest.ask(0.0, 0.0));
        match end {
            Ok((answer, _)) => println!("{name}: {answer}"),
            Err(error) => println!("{name}: {error}"),
        }
    }

    // `cargo run --release -p volume-4 --example ch10_cage -- --time` measures.
    if std::env::args().any(|word| word == "--time") {
        const CALLS: u32 = 1_000_000;
        let start = std::time::Instant::now();
        for call in 0..CALLS {
            autopilot.ask(0.03, f64::from(call) * 1e-8)?;
        }
        println!("{:?} for a call", start.elapsed() / CALLS);
    }
    Ok(())
}
