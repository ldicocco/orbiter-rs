//! Files full of numbers, as the orbital theories and the fields of gravity have them.
//!
//! New: the original reads them with C++ streams, which stay silent about mistakes

use std::str::FromStr;

use crate::config::{Mistake, Problem};

// ANCHOR: table
/// The words of a text, one after the other, with spaces or commas between them. Lines have
/// no meaning, but a mistake names its line.
pub struct Table<'a> {
    words: Box<dyn Iterator<Item = (usize, &'a str)> + 'a>,
    /// The number of the line that was read last.
    line: usize,
}

impl<'a> Table<'a> {
    /// Begins at the start of a text.
    pub fn new(text: &'a str) -> Self {
        let words = text.lines().zip(1..).flat_map(|(line, number)| {
            line.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|word| !word.is_empty())
                .map(move |word| (number, word))
        });
        Self {
            words: Box::new(words),
            line: 1,
        }
    }

    /// The next number. The type says which kind of number it must be. A bracket next to it
    /// does not count: such tables have often been a part of a program.
    pub fn number<T: FromStr>(&mut self) -> Result<T, Mistake> {
        let (line, word) = self.words.next().ok_or(Mistake {
            line: self.line,
            text: String::new(),
            problem: Problem::End,
        })?;
        self.line = line;
        let number = word.trim_matches(['{', '}', ';']);
        number.parse().map_err(|_| Mistake {
            line,
            text: word.to_owned(),
            problem: Problem::Numbers {
                wanted: 1,
                found: 0,
            },
        })
    }

    /// The next `N` numbers.
    pub fn numbers<const N: usize>(&mut self) -> Result<[f64; N], Mistake> {
        let mut numbers = [0.0; N];
        for number in &mut numbers {
            *number = self.number()?;
        }
        Ok(numbers)
    }
}
// ANCHOR_END: table

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_one_after_the_other() {
        let mut table = Table::new("2\n 1.5,-3e2\n\n7} , oops");
        assert_eq!(table.number::<usize>(), Ok(2));
        assert_eq!(table.numbers(), Ok([1.5, -300.0, 7.0]));
        assert_eq!(
            table.number::<f64>().unwrap_err().to_string(),
            "line 4: `oops`: expected a number"
        );
        assert_eq!(table.number::<f64>().unwrap_err().problem, Problem::End);
    }
}
