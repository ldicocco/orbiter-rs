// harness: run timeout=60
//! Appendix B: how many functions of the original a script finds here, and what the
//! others need.

use orbiter_script::names::{TABLES, missing, offered};

/// The names of a table that nobody has yet, by what they need.
fn by_reason(table: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for it in missing(table) {
        match groups.iter_mut().find(|(reason, _)| *reason == it.reason) {
            Some((_, names)) => names.push(it.name),
            None => groups.push((it.reason, vec![it.name])),
        }
    }
    groups
}

/// Prints names in lines of a readable width.
fn print_names(names: &[&str]) {
    let mut line = String::from("   ");
    for name in names {
        if line.len() + 1 + name.len() > 84 {
            println!("{line}");
            line = String::from("   ");
        }
        line = format!("{line} {name}");
    }
    println!("{line}");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("table     here  missing");
    let [mut here, mut away] = [0; 2];
    for table in TABLES {
        let count = [offered(table)?.len(), missing(table).count()];
        // Whatever `vi` has is in the list of `v` as well.
        if table != "vi" {
            here += count[0];
            away += count[1];
        }
        println!("{table:<8} {:>5} {:>8}", count[0], count[1]);
    }
    println!("together {here:>5} {away:>8}  (without vi)");
    for (table, title) in [("oapi", "oapi"), ("v", "a ship"), ("clbk", "clbk")] {
        println!("\nmissing in {title}:");
        // A function that only works while a script describes its ship is not missing.
        let drafts = offered("vi")?;
        for (reason, names) in by_reason(table) {
            let is_away = |name: &&str| table != "v" || !drafts.contains(*name);
            let names: Vec<_> = names.into_iter().filter(is_away).collect();
            if !names.is_empty() {
                println!("  {reason}");
                print_names(&names);
            }
        }
    }
    println!("\nonly while a script describes its ship:");
    let ships = offered("v")?;
    let drafts = offered("vi")?;
    let early: Vec<_> = drafts.difference(&ships).map(String::as_str).collect();
    print_names(&early);
    Ok(())
}
