//! Every function that the original has for scripts is here, or a list says why not.
//!
//! New: the original has no tests.

use std::collections::BTreeSet;
use std::path::Path;

use bevy::prelude::World;
use orbiter_script::names::{missing, offered};
use orbiter_script::{Cage, Interpreter};

/// The names in a table of a file of the original, such as `{"rand", oapi_rand},`.
fn registered(file: &str, table: &str) -> BTreeSet<String> {
    let folder = "../../upstream/Src/Module/LuaScript/LuaInterpreter";
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(folder)
        .join(file);
    let text = std::fs::read(path).expect("a file of the original");
    let text = String::from_utf8_lossy(&text);
    let begins = format!("luaL_reg {table}[]");
    let lines = text.lines().skip_while(|line| !line.contains(&begins));
    let lines = lines.take_while(|line| !line.trim().starts_with("};"));
    let entries = lines.filter_map(|line| line.trim().strip_prefix("{\""));
    let names = entries.filter_map(|entry| entry.split_once('"'));
    names.map(|(name, _)| name.to_owned()).collect()
}

/// The names that this port has in a table, and those that it does not have.
fn ours(table: &str) -> [BTreeSet<String>; 2] {
    let missing: Vec<_> = missing(table).map(|it| it.name.to_owned()).collect();
    let count = missing.len();
    let missing: BTreeSet<_> = missing.into_iter().collect();
    assert_eq!(missing.len(), count, "{table}: a name is there twice");
    let offered = offered(table).expect("a table");
    let both: Vec<_> = offered.intersection(&missing).collect();
    assert!(both.is_empty(), "{table} has {both:?}");
    [offered, missing]
}

#[test]
#[ignore = "needs upstream/, see tools/upstream.py"]
fn nothing_is_forgotten() {
    const FILES: [&str; 2] = ["Interpreter.cpp", "lua_vessel_mtd.cpp"];
    for (table, [file, name]) in [
        ("oapi", [FILES[0], "oapiLib"]),
        ("v", [FILES[1], "vesselLib"]),
        ("vessel", [FILES[1], "vesselAcc"]),
        ("vec", [FILES[0], "vecLib"]),
        ("mat", [FILES[0], "matLib"]),
        ("bit", [FILES[0], "bitLib"]),
    ] {
        let original = registered(file, name);
        assert!(!original.is_empty(), "{table}");
        let [offered, missing] = ours(table);
        let known: BTreeSet<_> = offered.union(&missing).cloned().collect();
        let forgotten: Vec<_> = original.difference(&known).collect();
        assert!(forgotten.is_empty(), "{table} has no {forgotten:?}");
        let invented: Vec<_> = missing.difference(&original).collect();
        assert!(
            invented.is_empty(),
            "{table}: {invented:?} is not in the original"
        );
        println!("{table}: {} and {} more", offered.len(), missing.len());
        let own: Vec<_> = offered.difference(&original).collect();
        println!("  only here: {own:?}");
    }
    // While a script describes a ship, it can use only functions of the original.
    let ships = registered(FILES[1], "vesselLib");
    let drafts = offered("vi").expect("a table");
    assert!(drafts.is_subset(&ships), "{:?}", drafts.difference(&ships));
}

/// The names between backticks in a text. Arguments behind a name are left away.
fn quoted(text: &str) -> BTreeSet<String> {
    let names = text.split('`').skip(1).step_by(2);
    names
        .map(|name| name.split('(').next().unwrap_or(name).to_owned())
        .collect()
}

/// What a row of the appendix says: its first cell, the names, and which of them are here.
struct Row {
    head: String,
    names: BTreeSet<String>,
    here: BTreeSet<String>,
}

/// The rows of all tables in a chapter of the appendix. The last cell of each one says
/// `all`, `none`, `all but` some names, or `only` some. Behind a semicolon is a remark.
fn rows(text: &str, chapter: &str) -> Vec<Row> {
    let lines = text
        .lines()
        .skip_while(|line| !line.starts_with(&format!("## {chapter}")))
        .skip(1)
        .take_while(|line| !line.starts_with("## "));
    let tables = lines.filter(|line| line.starts_with('|') && line.contains('`'));
    let rows = tables.map(|line| {
        let cells: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [first, second, last] = cells[..] else {
            panic!("three cells: {line}");
        };
        // In some tables the names are at the beginning.
        let has_names = chapter.starts_with("Small")
            || chapter.starts_with("The simulation")
            || chapter.starts_with("A ship:");
        let names = quoted(if has_names { second } else { first });
        let answer = last.split(';').next().unwrap_or(last);
        let told = quoted(answer);
        assert!(told.is_subset(&names), "{line}");
        let here = match answer {
            "all" => names.clone(),
            "none" => BTreeSet::new(),
            _ if answer.starts_with("all but ") => &names - &told,
            _ if answer.starts_with("only ") => told,
            _ => panic!("{line}"),
        };
        Row {
            head: first.to_owned(),
            names,
            here,
        }
    });
    rows.collect()
}

/// All names of some rows, and those that are here.
fn sum(rows: &[Row]) -> [BTreeSet<String>; 2] {
    let all = rows.iter().flat_map(|row| &row.names);
    let here = rows.iter().flat_map(|row| &row.here);
    [all.cloned().collect(), here.cloned().collect()]
}

/// Appendix B of the book says of every function whether it is here.
#[test]
fn the_appendix_tells_the_truth() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../volume-4/book/src/app-b-the-lua-interface.md");
    let text = std::fs::read_to_string(path).expect("the appendix");

    let ships = rows(&text, "A ship: `v:`");
    let (drafts, ships): (Vec<_>, Vec<_>) =
        ships.into_iter().partition(|row| row.head.contains("new"));
    let small = rows(&text, "Small tables");
    let of = |table: &str| {
        let row = small.iter().find(|row| quoted(&row.head).contains(table));
        let row = row.unwrap_or_else(|| panic!("no row for {table}"));
        [row.names.clone(), row.here.clone()]
    };
    let described = [
        ("oapi", sum(&rows(&text, "The simulation"))),
        ("v", sum(&ships)),
        ("proc", sum(&rows(&text, "Waiting"))),
        ("vec", of("vec")),
        ("mat", of("mat")),
        ("vessel", of("vessel")),
        ("term", of("term")),
        ("bit", of("bit")),
    ];
    let early = sum(&drafts)[1].clone();
    let ships = offered("v").expect("a table");
    let drafts = offered("vi").expect("a table");
    assert_eq!(early, &drafts - &ships, "only in `vi`");
    for (table, [names, here]) in described {
        let [offered, mut missing] = ours(table);
        if table == "v" {
            missing = &missing - &early;
        }
        println!("{table}: only here {:?}", &offered - &names);
        assert_eq!(&offered & &names, here, "{table}: what is here");
        assert_eq!(missing, &names - &here, "{table}: what is missing");
    }

    let [calls, called] = sum(&rows(&text, "A ship that is a script"));
    let silent = missing("clbk").map(|it| format!("clbk_{}", it.name));
    assert_eq!(&calls - &called, silent.collect(), "callbacks");

    let [names, here] = sum(&rows(&text, "Global names"));
    let list: Vec<_> = names.iter().map(|name| format!("'{name}'")).collect();
    let code = format!(
        "for _, name in ipairs {{ {} }} do if _G[name] == nil then print(name) end end",
        list.join(", ")
    );
    let mut script = Interpreter::new(Cage::default(), None).expect("a script");
    script.begin(code.as_bytes(), "names").expect("a program");
    script.step(&mut World::new(), true).expect("a list");
    let absent = script.take_lines().into_iter().map(|it| it.text);
    assert_eq!(&names - &here, absent.collect(), "global names");
}
