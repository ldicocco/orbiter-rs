//! The blocks of a scenario, from `BEGIN_NAME` to `END_NAME`, as pieces of text that can be
//! exchanged.
//!
//! Port of: Src/Orbiter/State.cpp, Src/Orbiter/Pane.cpp
//!
//! The original writes a new file from everything that it knows. We put what has
//! changed into the old one (see
//! [`Scenario::write_into`](crate::scenario::Scenario::write_into)).

use std::fmt;

// ANCHOR: block
/// The text of a block. `title` stands behind its name, as in `BEGIN_MFD Left`.
pub fn block(kind: &str, title: &str, content: impl fmt::Display) -> String {
    let first = format!("BEGIN_{kind} {title}");
    format!("{}\n{content}END_{kind}\n\n", first.trim_end())
}

/// Takes all blocks of some kinds out of a text, and puts something else in the place
/// of the first one. If there was none, this comes before the first block of the kinds
/// `next`, or at the end.
pub fn exchange(text: &str, kinds: &[&str], new: &str, next: &[&str]) -> String {
    /// Where in the text we are.
    enum Place<'a> {
        Outside,
        Inside(&'a str),
        /// The empty line after a block goes with it.
        Behind,
    }
    let mut kept = String::with_capacity(text.len() + new.len());
    let mut first = None;
    let mut place = Place::Outside;
    let mut rest = text;
    for line in text.split_inclusive('\n') {
        rest = &rest[line.len()..];
        place = match place {
            Place::Inside(kind) if is_edge(line, "END", kind) => Place::Behind,
            Place::Inside(kind) => Place::Inside(kind),
            Place::Behind if line.trim().is_empty() => Place::Outside,
            _ => {
                // A block without an end would take the rest of the text with it.
                let begins = |kind: &&&str| {
                    is_edge(line, "BEGIN", kind)
                        && rest.lines().any(|line| is_edge(line, "END", kind))
                };
                match kinds.iter().find(begins) {
                    Some(kind) => {
                        first.get_or_insert(kept.len());
                        Place::Inside(kind)
                    }
                    None => {
                        kept.push_str(line);
                        Place::Outside
                    }
                }
            }
        };
    }
    let place = first.unwrap_or_else(|| {
        let mut before = 0;
        let mut lines = kept.split_inclusive('\n');
        let found = lines.find(|line| {
            before += line.len();
            next.iter().any(|kind| is_edge(line, "BEGIN", kind))
        });
        before - found.map_or(0, str::len)
    });
    // The last line of a file may have no end.
    let is_open = place > 0 && !kept[..place].ends_with('\n') && !new.is_empty();
    let new = format!("{}{new}", if is_open { "\n" } else { "" });
    // Files from Windows have two characters at the end of a line.
    let is_windows = text.contains("\r\n");
    let new = if is_windows {
        new.replace('\n', "\r\n")
    } else {
        new
    };
    kept.insert_str(place, &new);
    kept
}

/// Whether a line begins or ends a block of this kind. A comment may follow.
fn is_edge(line: &str, edge: &str, kind: &str) -> bool {
    let line = line.split(';').next().unwrap_or_default();
    let word = line.split_whitespace().next().unwrap_or_default();
    word.split_once('_').is_some_and(|(first, rest)| {
        first.eq_ignore_ascii_case(edge) && rest.eq_ignore_ascii_case(kind)
    })
}
// ANCHOR_END: block

/// Gives a scenario another description. C++: `State::Write`.
pub fn describe(text: &str, description: &str) -> String {
    let kinds = ["DESC", "HYPERDESC", "URLDESC"];
    let new = block("DESC", "", format_args!("{description}\n"));
    exchange(text, &kinds, &new, &["ENVIRONMENT"])
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLIGHT: &str = "BEGIN_DESC\nA flight\nEND_DESC\n\n\
        BEGIN_ENVIRONMENT\n  System Sol\nEND_ENVIRONMENT\n\n\
        BEGIN_MFD Left\n  TYPE Orbit\nEND_MFD\n\n\
        BEGIN_mfd Right\n  TYPE Map\nEND_mfd\n\n\
        BEGIN_SHIPS\nEND_SHIPS\n";

    #[test]
    fn a_block_takes_the_place_of_older_ones() {
        let new = block("MFD", "3", "  TYPE Surface\n");
        let changed = exchange(FLIGHT, &["MFD"], &new, &["SHIPS"]);
        let (before, rest) = FLIGHT.split_once("BEGIN_MFD").expect("a block");
        let (_, after) = rest.split_once("END_mfd\n\n").expect("a block");
        assert_eq!(changed, format!("{before}{new}{after}"));
        // Again and again: nothing grows.
        assert_eq!(exchange(&changed, &["MFD"], &new, &["SHIPS"]), changed);
        assert_eq!(new, "BEGIN_MFD 3\n  TYPE Surface\nEND_MFD\n\n");
    }

    #[test]
    fn a_new_block_comes_before_the_ships() {
        let new = block("HUD", "", "  TYPE Orbit\n");
        let changed = exchange(FLIGHT, &["HUD"], &new, &["SHIPS"]);
        let expected = FLIGHT.replace("BEGIN_SHIPS", &format!("{new}BEGIN_SHIPS"));
        assert_eq!(changed, expected);
        assert_eq!(
            exchange("nothing\n", &["HUD"], &new, &["SHIPS"]),
            "nothing\n".to_owned() + &new
        );
    }

    #[test]
    fn nothing_is_lost_in_a_file_with_a_flaw() {
        let new = block("MFD", "Left", "  TYPE Map\n");
        // The last line has no end.
        assert_eq!(
            exchange("END_SHIPS", &["MFD"], &new, &[]),
            format!("END_SHIPS\n{new}")
        );
        assert_eq!(exchange("END_SHIPS", &["MFD"], "", &[]), "END_SHIPS");
        // A comment follows without a space.
        let text = "BEGIN_MFD Left\nEND_MFD;old\nBEGIN_SHIPS\nEND_SHIPS\n";
        let changed = exchange(text, &["MFD"], "", &["SHIPS"]);
        assert_eq!(changed, "BEGIN_SHIPS\nEND_SHIPS\n");
        // The block has no end.
        let text = "BEGIN_MFD Left\n  TYPE Orbit\nBEGIN_SHIPS\nEND_SHIPS\n";
        let changed = exchange(text, &["MFD"], &new, &["SHIPS"]);
        assert!(changed.ends_with(&format!("{new}BEGIN_SHIPS\nEND_SHIPS\n")));
    }

    #[test]
    fn files_from_windows_stay_so() {
        let windows = FLIGHT.replace('\n', "\r\n");
        let changed = describe(&windows, "Two\nlines");
        assert!(
            changed
                .starts_with("BEGIN_DESC\r\nTwo\r\nlines\r\nEND_DESC\r\n\r\nBEGIN_ENV")
        );
        assert_eq!(
            changed.matches('\n').count(),
            changed.matches("\r\n").count()
        );
    }

    #[test]
    fn there_is_only_one_description() {
        let text =
            "BEGIN_HYPERDESC\n<h1>A flight</h1>\nEND_HYPERDESC\nBEGIN_ENVIRONMENT\n";
        let changed = describe(text, "Saved");
        assert_eq!(
            changed,
            "BEGIN_DESC\nSaved\nEND_DESC\n\nBEGIN_ENVIRONMENT\n"
        );
        assert_eq!(describe("", "Saved"), "BEGIN_DESC\nSaved\nEND_DESC\n\n");
    }
}
