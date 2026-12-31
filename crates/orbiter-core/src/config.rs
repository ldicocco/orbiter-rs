//! Orbiter's text format: `Key = Value`, lists between `BEGIN_X` and `END_X`, comments.
//!
//! Port of: Src/Orbiter/Config.cpp, Src/Orbiter/Util.cpp
//! Not ported: the settings of the program, which are in the same file
//!
//! The original's functions are `GetItemString` and its family, `FindLine` and
//! `trim_string`. A [`Config`] borrows the text and remembers where everything was, so
//! that an error can name the line. Files are read by [`files`](crate::files).

use std::fmt;

// ANCHOR: line
/// A line without its comment and the spaces around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// The number of the line in the file; the first one is 1.
    pub number: usize,
    /// What is left of it.
    pub text: &'a str,
}

impl<'a> Line<'a> {
    /// The line as `Key = Value`. The value is empty if there is no `=`.
    fn item(self) -> Item<'a> {
        let (key, value) = self.text.split_once('=').unwrap_or((self.text, ""));
        Item {
            line: self,
            key: trimmed(key),
            value: trimmed(value),
        }
    }

    /// The line as a word and what follows it, as in a scenario: `STATUS Orbiting Earth`.
    pub fn entry(self) -> Item<'a> {
        self.content().entry()
    }

    /// The line as a value without a key, as in a list of numbers.
    pub fn content(self) -> Item<'a> {
        Item {
            line: self,
            key: "",
            value: self.text,
        }
    }

    /// Whether the line is this word, in upper or lower case.
    pub fn is(self, word: &str) -> bool {
        self.text.eq_ignore_ascii_case(word)
    }
}
// ANCHOR_END: line

fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r'])
}

// ANCHOR: config
/// A file, cut into lines.
#[derive(Clone, Debug, Default)]
pub struct Config<'a> {
    lines: Vec<Line<'a>>,
    /// How many of the lines are before `END_PARSE`, which hides the items after it.
    visible: usize,
}

impl<'a> Config<'a> {
    /// Cuts a text into lines. Any text is a valid file: what is wrong with it can only
    /// be said when somebody asks for a value.
    pub fn parse(text: &'a str) -> Self {
        let lines: Vec<_> = text
            .lines()
            .zip(1..)
            .map(|(text, number)| {
                let content = text.split_once(';').map_or(text, |(content, _)| content);
                Line {
                    number,
                    text: trimmed(content),
                }
            })
            .filter(|line| !line.text.is_empty())
            .collect();
        let end = lines.iter().position(|line| line.is("END_PARSE"));
        Self {
            visible: end.unwrap_or(lines.len()),
            lines,
        }
    }

    /// All lines before `END_PARSE` as items, in the order of the file.
    pub fn items(&self) -> impl Iterator<Item = Item<'a>> {
        self.lines[..self.visible].iter().map(|line| line.item())
    }

    /// The first item with this key. An item without a value counts as missing.
    /// C++: `GetItemString`.
    pub fn get(&self, key: &str) -> Option<Item<'a>> {
        self.items()
            .find(|item| item.key.eq_ignore_ascii_case(key))
            .filter(|item| !item.value.is_empty())
    }

    /// The lines between `BEGIN_NAME` and `END_NAME`. What stands behind the first of the
    /// two is ignored here. C++: `FindLine` and a loop.
    pub fn list(&self, name: &str) -> Option<&[Line<'a>]> {
        let begin = format!("BEGIN_{name}");
        let end = format!("END_{name}");
        let from = self
            .lines
            .iter()
            .position(|line| line.entry().key.eq_ignore_ascii_case(&begin))?;
        let inside = &self.lines[from + 1..];
        let count = inside.iter().position(|line| line.is(&end));
        Some(&inside[..count.unwrap_or(inside.len())])
    }

    /// A number, if the key is there. C++: `GetItemReal`.
    // DIVERGES: for a value that is no number the original keeps its default in silence.
    pub fn number(&self, key: &str) -> Result<Option<f64>, Mistake> {
        self.get(key).map(|item| item.number()).transpose()
    }

    /// Several numbers, if the key is there. C++: `GetItemVector`.
    pub fn numbers<const N: usize>(
        &self,
        key: &str,
    ) -> Result<Option<[f64; N]>, Mistake> {
        self.get(key).map(|item| item.numbers()).transpose()
    }

    /// `TRUE` or `FALSE`; a missing key is `FALSE`. C++: `GetItemBool`.
    pub fn flag(&self, key: &str) -> Result<bool, Mistake> {
        self.get(key).map_or(Ok(false), |item| item.flag())
    }
}
// ANCHOR_END: config

impl<'a> Config<'a> {
    /// Every list with this name, with what stands behind the name, as in
    /// `BEGIN_MFD Left`.
    pub fn lists(&self, name: &str) -> impl Iterator<Item = (&'a str, &[Line<'a>])> {
        let [begin, end] = ["BEGIN", "END"].map(|word| format!("{word}_{name}"));
        let lines = self.lines.iter().zip(1..);
        lines.filter_map(move |(line, next)| {
            let entry = line.entry();
            let inside = self.lines.get(next..).filter(|_| entry.is(&begin))?;
            let count = inside.iter().position(|line| line.is(&end));
            Some((entry.value, &inside[..count.unwrap_or(inside.len())]))
        })
    }

    /// The line behind which the list `name` can go on: its last one, or `BEGIN_NAME` if
    /// there is nothing in it.
    pub(crate) fn last_of(&self, name: &str) -> Option<Line<'a>> {
        let begin = format!("BEGIN_{name}");
        let first = self.lines.iter().find(|line| line.entry().is(&begin))?;
        self.list(name)?.last().or(Some(first)).copied()
    }
}

// ANCHOR: item
/// A key and its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item<'a> {
    /// The whole line.
    pub line: Line<'a>,
    /// The key, as it is written in the file.
    pub key: &'a str,
    /// Everything behind it, without the comment.
    pub value: &'a str,
}

impl<'a> Item<'a> {
    /// Whether the item has this key, in upper or lower case.
    pub fn is(&self, key: &str) -> bool {
        self.key.eq_ignore_ascii_case(key)
    }

    /// The value, cut again into a word and what follows it.
    pub fn entry(self) -> Self {
        let (key, value) = self
            .value
            .split_once([' ', '\t'])
            .unwrap_or((self.value, ""));
        Self {
            line: self.line,
            key,
            value: trimmed(value),
        }
    }

    /// The value as a number.
    pub fn number(&self) -> Result<f64, Mistake> {
        self.numbers().map(|[number]| number)
    }

    /// The first `N` numbers of the value.
    pub fn numbers<const N: usize>(&self) -> Result<[f64; N], Mistake> {
        let numbers: Vec<_> = Numbers(self.value).take(N).collect();
        let found = numbers.len();
        numbers
            .try_into()
            .map_err(|_| self.mistake(Problem::Numbers { wanted: N, found }))
    }

    /// All numbers up to the first thing that is none.
    pub fn all_numbers(&self) -> impl Iterator<Item = f64> + use<'a> {
        Numbers(self.value)
    }

    /// The value as `TRUE` or `FALSE`.
    pub fn flag(&self) -> Result<bool, Mistake> {
        let begins_with = |word: &str| {
            let start = self.value.get(..word.len());
            start.is_some_and(|start| start.eq_ignore_ascii_case(word))
        };
        if begins_with("TRUE") {
            Ok(true)
        } else if begins_with("FALSE") {
            Ok(false)
        } else {
            Err(self.mistake(Problem::Flag))
        }
    }

    /// Something is wrong with this item.
    pub fn mistake(&self, problem: Problem) -> Mistake {
        Mistake {
            line: self.line.number,
            text: self.line.text.to_owned(),
            problem,
        }
    }
}
// ANCHOR_END: item

// ANCHOR: numbers
/// Numbers as C's `scanf` finds them: each one is as long as possible, and whatever comes
/// after the last one is left alone. Hexadecimal numbers and `nan` are not recognized.
struct Numbers<'a>(&'a str);

impl Iterator for Numbers<'_> {
    type Item = f64;

    fn next(&mut self) -> Option<f64> {
        let text = self.0.trim_ascii_start();
        let digits = |from: usize| {
            let rest = &text.as_bytes()[from..];
            rest.iter().take_while(|byte| byte.is_ascii_digit()).count()
        };
        let sign = |from: usize| usize::from(text[from..].starts_with(['+', '-']));
        let whole = sign(0);
        let mut end = whole + digits(whole);
        let mut count = end - whole;
        if text[end..].starts_with('.') {
            let decimals = digits(end + 1);
            count += decimals;
            end += 1 + decimals;
        }
        if count == 0 {
            return None;
        }
        if text[end..].starts_with(['e', 'E']) {
            // Only an exponent with digits is one: "2 eggs" and "2e" are 2.
            let power = end + 1 + sign(end + 1);
            let length = digits(power);
            if length > 0 {
                end = power + length;
            }
        }
        let (number, rest) = text.split_at(end);
        self.0 = rest;
        number.parse().ok()
    }
}
// ANCHOR_END: numbers

// ANCHOR: mistake
/// What is wrong with a file, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    /// The line.
    pub line: usize,
    /// What it says.
    pub text: String,
    /// Why this is wrong.
    pub problem: Problem,
}

/// Why a value cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// Not enough numbers.
    Numbers {
        /// How many there should be.
        wanted: usize,
        /// How many there are.
        found: usize,
    },
    /// Neither `TRUE` nor `FALSE`.
    Flag,
    /// The file ends where something should follow.
    End,
    /// The value names a script, and the script makes a mistake. These are its words.
    Script(String),
}

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            line,
            text,
            problem,
        } = self;
        write!(f, "line {line}: `{text}`: ")?;
        match problem {
            Problem::Numbers { wanted: 1, .. } => f.write_str("expected a number"),
            Problem::Numbers { wanted, found } => {
                write!(f, "expected {wanted} numbers, found {found}")
            }
            Problem::Flag => f.write_str("expected TRUE or FALSE"),
            Problem::End => f.write_str("the file ends too early"),
            Problem::Script(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for Mistake {}
// ANCHOR_END: mistake

#[cfg(test)]
mod tests {
    use orbiter_golden::{cases, number, section};

    use super::*;

    const EARTH: &str = "\
; === Configuration file ===
Name = Earth
\tmass=5.97e+24;[kg]
Mass = 1
Size = 6.37101e6 ; mean radius
Color = 0.7 0.85 1.0
Clouds = TRUE
Empty =
BEGIN_BASES
  Canaveral
  Baikonur ; far away
END_BASES
END_PARSE
Radius = 12
";

    #[test]
    fn the_first_item_with_a_key_counts() {
        let config = Config::parse(EARTH);
        assert_eq!(config.number("MASS"), Ok(Some(5.97e24)));
        assert_eq!(config.number("Size"), Ok(Some(6.371_01e6)));
        assert_eq!(config.numbers("Color"), Ok(Some([0.7, 0.85, 1.0])));
        assert_eq!(config.get("name").map(|item| item.value), Some("Earth"));
        assert_eq!(config.flag("Clouds"), Ok(true));
        assert_eq!(config.flag("Rings"), Ok(false));
        assert_eq!(config.get("Empty"), None);
        assert_eq!(config.get("Radius"), None, "hidden by END_PARSE");
    }

    #[test]
    fn a_list_has_lines() {
        let config = Config::parse(EARTH);
        let bases = config.list("Bases").expect("a list");
        let names: Vec<_> = bases.iter().map(|line| line.text).collect();
        assert_eq!(names, ["Canaveral", "Baikonur"]);
        assert_eq!(bases[1].number, 11);
        assert!(config.list("SHIPS").is_none());
    }

    #[test]
    fn a_mistake_knows_its_place() {
        let config = Config::parse("Name = Earth\nMass = heavy\nColor = 1 2 blue\n");
        let mistake = config.number("Mass").unwrap_err();
        assert_eq!(
            mistake.to_string(),
            "line 2: `Mass = heavy`: expected a number"
        );
        let mistake = config.numbers::<3>("Color").unwrap_err();
        assert_eq!(
            mistake.to_string(),
            "line 3: `Color = 1 2 blue`: expected 3 numbers, found 2"
        );
    }

    /// The oracle asked C's `sscanf`.
    #[test]
    fn numbers_are_those_of_scanf() {
        for case in cases(&section("math", "config")) {
            let text = case["text"].as_str().expect("a text");
            let ours: Vec<_> = Numbers(text).take(3).collect();
            let golden: Vec<_> = cases(&case["numbers"]).iter().map(number).collect();
            assert_eq!(ours, golden, "{text:?}");
        }
    }
}
