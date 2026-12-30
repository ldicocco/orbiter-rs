//! What a scenario tells about itself: a few paragraphs, sometimes with the tags of a
//! web page.
//!
//! Port of: Src/Orbiter/TabScenario.cpp
//! Not ported: descriptions in help files of Windows (`URLDESC`)

use crate::config::Config;

// ANCHOR: paragraph
/// A paragraph, or a heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paragraph {
    /// Whether this is a heading.
    pub is_heading: bool,
    /// Its text, in pieces that look different.
    pub runs: Vec<Run>,
}

/// Words that look the same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The words.
    pub text: String,
    /// Whether they stand out: bold or italic.
    pub is_strong: bool,
}
// ANCHOR_END: paragraph

/// The description of a scenario, or of a folder with scenarios (in the file
/// `Description.txt`). It is empty if there is none.
/// C++: `ScanFileDesc`, `ScenarioTab::ScenarioChanged`.
pub fn read(text: &str) -> Vec<Paragraph> {
    let config = Config::parse(text);
    // The numbers of the first and the last line inside. `Config` leaves out empty
    // lines and comments, but in a description they mean something.
    let block = |kind| {
        let lines = config.list(kind)?;
        let (first, last) = (lines.first()?, lines.last()?);
        let count = last.number + 1 - first.number;
        Some(text.lines().skip(first.number - 1).take(count))
    };
    match (block("HYPERDESC"), block("DESC")) {
        (Some(lines), _) => tagged(&lines.collect::<Vec<_>>().join(" ")),
        (None, Some(lines)) => plain(lines),
        (None, None) => Vec::new(),
    }
}

/// A text without tags. Paragraphs are separated by an empty line.
fn plain<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Paragraph> {
    let lines: Vec<_> = lines.map(str::trim).collect();
    let paragraphs = lines.split(|line| line.is_empty());
    let paragraphs = paragraphs.filter(|lines| !lines.is_empty());
    paragraphs
        .map(|lines| Paragraph {
            is_heading: false,
            runs: vec![Run {
                text: lines.join(" "),
                is_strong: false,
            }],
        })
        .collect()
}

// ANCHOR: tagged
/// A text with tags. We know only those that change how a text looks, and forget all
/// others.
/// C++: `Html2Text`.
fn tagged(text: &str) -> Vec<Paragraph> {
    let mut paragraphs = vec![Paragraph::default()];
    let mut is_strong = false;
    // What comes before the first tag is a piece without one.
    let text = format!(">{text}");
    for piece in text.split('<') {
        let (tag, words) = match piece.split_once('>') {
            Some((tag, words)) => (tag.trim().to_ascii_lowercase(), words.to_owned()),
            // This was no tag, but the sign itself.
            None => (String::new(), format!("<{piece}")),
        };
        let name = tag.split_whitespace().next().unwrap_or_default();
        match name {
            "p" | "/p" | "br" | "br/" | "li" | "h1" | "/h1" | "h2" | "/h2" => {
                paragraphs.push(Paragraph {
                    is_heading: matches!(name, "h1" | "h2"),
                    ..Paragraph::default()
                });
                is_strong = false;
            }
            "i" | "b" | "em" | "strong" => is_strong = true,
            "/i" | "/b" | "/em" | "/strong" => is_strong = false,
            _ => {}
        }
        if let Some(paragraph) = paragraphs.last_mut() {
            paragraph.push(&without_symbols(&words), is_strong);
        }
    }
    paragraphs.retain_mut(Paragraph::trim);
    paragraphs
}
// ANCHOR_END: tagged

impl Paragraph {
    /// Adds words. Several spaces in a row count as one.
    fn push(&mut self, words: &str, is_strong: bool) {
        let begins = words.starts_with(char::is_whitespace);
        let ends = words.ends_with(char::is_whitespace);
        let inside = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let gap = |is_there| if is_there { " " } else { "" };
        let text = if inside.is_empty() {
            gap(begins).to_owned()
        } else {
            format!("{}{inside}{}", gap(begins), gap(ends))
        };
        match self.runs.last_mut() {
            Some(run) if run.is_strong == is_strong => {
                let is_twice = run.text.ends_with(' ') && begins;
                run.text += if is_twice { text.trim_start() } else { &text };
            }
            _ if text.is_empty() => {}
            _ => self.runs.push(Run { text, is_strong }),
        }
    }

    /// Takes the spaces away from both ends. The answer is whether something is left.
    fn trim(&mut self) -> bool {
        if let Some(first) = self.runs.first_mut() {
            first.text = first.text.trim_start().to_owned();
        }
        if let Some(last) = self.runs.last_mut() {
            last.text.truncate(last.text.trim_end().len());
        }
        self.runs.retain(|run| !run.text.is_empty());
        !self.runs.is_empty()
    }
}

/// Exchanges `&lt;` and its relatives for what they mean.
fn without_symbols(text: &str) -> String {
    let symbols = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&le;", "≤"),
        ("&ge;", "≥"),
        ("&nbsp;", "\u{a0}"),
        ("&deg;", "°"),
        ("&quot;", "\""),
        // The last one, or else `&amp;lt;` would become `<`.
        ("&amp;", "&"),
    ];
    symbols
        .iter()
        .fold(text.to_owned(), |text, (symbol, meaning)| {
            text.replace(symbol, meaning)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(paragraph: &Paragraph) -> String {
        let runs = paragraph.runs.iter().map(|run| match run.is_strong {
            true => format!("*{}*", run.text),
            false => run.text.clone(),
        });
        let mark = if paragraph.is_heading { "# " } else { "" };
        mark.to_owned() + &runs.collect::<String>()
    }

    fn texts(scenario: &str) -> Vec<String> {
        read(scenario).iter().map(text).collect()
    }

    #[test]
    fn an_empty_line_begins_a_paragraph() {
        let scenario = "BEGIN_DESC\nA flight\nto the Moon; and back.\n\n\nLater.\n\
                        END_DESC\nBEGIN_ENVIRONMENT\n";
        assert_eq!(
            texts(scenario),
            ["A flight to the Moon; and back.", "Later."]
        );
        assert!(texts("BEGIN_ENVIRONMENT\nEND_ENVIRONMENT\n").is_empty());
        assert!(texts("BEGIN_DESC\nEND_DESC\n").is_empty());
    }

    #[test]
    fn tags_make_headings_and_paragraphs() {
        let scenario = "BEGIN_HYPERDESC\n<h1>Docked</h1>\n<p>The <a href=\"x\">glider</a>\n\
             is <i>docked </i>at\nthe ISS &amp; waits. </p>\n<p>\n</p><P>h &lt; 5 km\n\
             END_HYPERDESC\nBEGIN_DESC\nNot this one\nEND_DESC\n";
        let expected = [
            "# Docked",
            "The glider is *docked *at the ISS & waits.",
            "h < 5 km",
        ];
        assert_eq!(texts(scenario), expected);
    }

    #[test]
    fn a_tag_that_never_ends_is_text() {
        assert_eq!(texts("BEGIN_HYPERDESC\n1 < 2\nEND_HYPERDESC\n"), ["1 < 2"]);
        assert_eq!(without_symbols("&amp;lt;"), "&lt;");
    }
}
