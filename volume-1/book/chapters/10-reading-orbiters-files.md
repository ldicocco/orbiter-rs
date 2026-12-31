# Chapter 10 · Reading Orbiter's Files

Twenty-five years of Orbiter have produced thousands of planets, ships and flights, and all of them
are text files. A port that can read them inherits a universe. The format looks trivial, a key, an
equals sign and a value, until you meet the challenge flights whose date is `MJD` followed by
nothing, the four configuration files that contain a Lua program, and the pilot who writes
`Size = 6371 km`.

So far our bodies came from a small table in the code, and our ships from the examples. From this
chapter on they come from the same files that the original reads.

**In this chapter you will learn:**

- which files describe the solar system and a flight, and how they refer to each other
- why a forgiving format needs an especially exact description
- how to cut a text into pieces without copying it, and what the lifetime `'a` has to do with it
- how to write errors that help the person who made the file
- how to find files as Windows does, on a system that cares about upper case
- how to test a reader with hundreds of real files

## Getting the files

The files belong to the original, and this repository does not contain them. Two commands bring
them:

```sh
python3 tools/upstream.py fetch     # the original's repository, about 400 MB
python3 tools/upstream.py data      # its data files, laid out like an installation
```

The second one makes a folder `data/` that looks like the folder in which a Windows user has
installed Orbiter. If you have such an installation, you can use it instead: every program of this
chapter takes the folder as its argument.

![How Orbiter's text files refer to each other, from a scenario down to a texture.](../images/ch10-files.svg)

A **scenario** is the beginning of a flight. It names a planetary system, usually `Sol`. The file of
the system names the bodies, and every body has its own file. We follow the left side of the picture
down to the bodies. The right side, ships and their shapes, belongs to Volume 2.

> [!NOTE]
> Since 2026 the original has a second set of files for the planets, made for NASA's SPICE toolkit.
> They have the same names, in folders called `SPICE`, and slightly different numbers. Here we read
> the classic ones. The others get their turn in Volume 4, Chapter 12.

## A format without a description

Nobody ever wrote down the rules of this format. The rules are what the original's reader does. Here
is the beginning of the Earth's file, shortened:

```text
; === Configuration file for planet Earth ===
Name = Earth
Module = Earth
ErrorLimit = 1e-8
; === Physical Parameters ===
Mass = 5.973698968e+24
;Size = 6.378165e6             ; equatorial radius
Size = 6.37101e6               ; mean radius
```

From the code of `GetItemString` and its family we collect:

1. A semicolon begins a comment. Spaces and tabs around keys and values do not count.
2. Upper and lower case are the same in keys.
3. If a key appears twice, the *first* one counts. If this one has no value, the key counts as
   missing, even if there is a second one.
4. A line `END_PARSE` ends the search. Everything after it is invisible.
5. Between `BEGIN_NAME` and `END_NAME` there may be a list of lines with their own rules.
6. A number is whatever C's function `sscanf` takes for one: the *longest beginning* of the value
   that looks like a number. The rest is ignored.

The last rule is the interesting one. `Size = 6371 km` is a valid line, and the size is 6371 meters.
`Size = 1.4D3`, as a Fortran programmer would write, is 1.4 and not 1400. A forgiving reader never
complains, and that is not the same as being right.

What about the fourth rule? The instruments that are written in Lua keep their settings and their
program in one file:

```text
Name = Attitude RCS
Script = Attitude.cfg
Key = 0x19 ; 'T'
END_PARSE
```

After this line comes the program. Our reader has to stop where the original stops, or it would find
items like `page = 1` in the middle of it.

> [!TIP]
> When a format has no description, collect three things before writing a line of code: what the old
> reader accepts, what the existing files contain, and what a person might write by mistake. The
> parser is then the shortest text that agrees with all three.

## Cutting without copying

The original opens the file, looks for one key from the first line on, and closes it. For the next
key it begins again. The Earth's file has 3338 lines. This is slow, but there is a better reason to
do it differently: a reader that has forgotten everything but the value cannot say in which *line*
the value was.

We cut the text once and remember where every piece came from:

```rust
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
```

A `Line` has no text of its own. It has a `&'a str`, a view of a part of the file's text that
somebody else keeps. The name `'a` stands for the time during which that text exists, and `Line<'a>`
says to the compiler: this value must not live longer than the text it looks at. If you try to give
a `Line` away and drop the text, the program does not compile.

![A line of a file, and the three slices of it that the reader remembers.](../images/ch10-line.svg)

The same is true for `Item<'a>` and `Config<'a>`. Look at the functions `item` and `entry` once
more. They take a `Line<'a>` and give an `Item<'a>` with the *same* `'a`: the item does not depend
on the `Line`, which is gone at the end of the function, but on the text behind it.

A `Config` is a list of lines, without the empty ones:

```rust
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
```

`parse` cannot fail. In this format every text is a valid file, even a novel. What is wrong with it
can only be said when somebody asks for a value and says what kind of value it should be.

Several small tools of the standard library do the work here:

- `split_once(';')` gives the two sides of the first semicolon, or `None` if there is none. `map_or`
  turns this into "the left side, or everything".
- `zip(1..)` numbers the lines, from 1, as every text editor does.
- `find(…).filter(…)` is rule 3 in one line. `find` takes the first item with the key; `filter` then
  throws it away if it is empty. In the other order, `filter` before `find`, a second item would get
  its chance, and the rule would be broken.
- `transpose` turns an `Option<Result<f64, _>>` inside out, into a `Result<Option<f64>, _>`. We want
  to treat "there is no such key", "here is the number" and "this is not a number" as three
  different cases, and to pass on only the last one with a question mark.

## Three answers instead of two

This last point is where we leave the original. Its functions return `true` or `false`. If the value
is missing, the variable keeps the default that it had before. If the value is *nonsense*, the same
happens. A planet with `Mass = heavy` gets the default mass, which is one kilogram; a comment in the
code calls it "desperate default". The planet is then a perfect ball of nothing, and nobody is told.

```rust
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
```

A `Mistake` carries the line, the text of the line and the reason. That is what the author of the
file needs. The comment in the code says `DIVERGES`: here the port does something else than the
original on purpose. A key that is missing has a default, as before, and a value that makes no sense
is an error.

Note what we do *not* change. `Size = 6371 km` remains 6371 meters. There may be files out there
with a unit behind the number that have worked for twenty years. Being stricter than the original is
allowed where the original goes wrong. Where it works, we do the same.

### A number is what `sscanf` says

Rust's own `parse::<f64>()` is strict: it wants the whole text to be a number. So we have to find
out ourselves how far the number goes, and then give this part to `parse`:

```rust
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
```

It follows a number from left to right: a sign, digits, perhaps a point and more digits, perhaps an
exponent. The exponent is the tricky part. In `2 eggs` and in `2e` the letter does not belong to the
number, because no digit follows. The `if length > 0` decides that.

Since `Numbers` is an iterator, one number, three numbers and all numbers are the same thing with
different ends:

```rust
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
```

`numbers::<3>()` returns `[f64; 3]`, not a list that might have two entries. The number of numbers
is part of the type, and the caller can write `let [x, y, z] = item.numbers()?;`. How many are
wanted is usually clear to the compiler from the place where they go.

## Files as Windows sees them

On Windows `Config\Earth.cfg`, `CONFIG\EARTH.CFG` and `config/earth.cfg` are the same file. On Linux
they are three, and usually only one of them exists. On a Mac it depends on how the disk was
formatted. Authors of scenarios have never had a reason to be careful, so our reader must find files
as Windows does:

```rust
/// The folder that contains `Config`, `Scenarios` and the others, and the folders of
/// add-ons, which look the same.
#[derive(Clone, Debug)]
pub struct Installation {
    root: PathBuf,
    /// What is in the first of them hides a file with the same path in all others.
    add_ons: Vec<PathBuf>,
    /// Programs that describe ships.
    modules: Modules,
}

impl Installation {
    /// An installation in this folder.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            add_ons: Vec::new(),
            modules: Modules::default(),
        }
    }

    /// Finds a file by its path below the folder, such as `Config\Earth.cfg`. Upper and
    /// lower case do not matter, and both kinds of slashes separate folders.
    pub fn find(&self, path: &str) -> Result<PathBuf, FileError> {
        self.all(path).next().ok_or_else(|| FileError {
            path: self.root.join(path),
            problem: FileProblem::Missing,
        })
    }

    /// All files or folders with a path below one of the folders. The one that counts is
    /// the first.
    pub(crate) fn all(&self, path: &str) -> impl Iterator<Item = PathBuf> {
        let roots = self.add_ons.iter().chain([&self.root]);
        roots.flat_map(move |root| below(root.clone(), path))
    }

    /// The names of the files in a folder that end with `.extension`, sorted. A folder
    /// that does not exist has none.
    pub fn names(&self, folder: &str, extension: &str) -> Vec<String> {
        self.entries(folder, |name, _| {
            name.rsplit_once('.')
                .is_some_and(|(_, end)| end.eq_ignore_ascii_case(extension))
        })
    }

    /// The names of the folders in a folder, sorted.
    pub fn folders(&self, folder: &str) -> Vec<String> {
        self.entries(folder, |_, path| path.is_dir())
    }

    /// The names of everything in a folder that the caller wants, sorted.
    fn entries(
        &self,
        folder: &str,
        is_wanted: impl Fn(&str, &Path) -> bool,
    ) -> Vec<String> {
        let entries = self
            .all(folder)
            .filter_map(|path| fs::read_dir(path).ok())
            .flatten()
            .flatten();
        let mut names: Vec<_> = entries
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                is_wanted(&name, &entry.path()).then_some(name)
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Reads a text file.
    pub fn read(&self, path: &str) -> Result<TextFile, FileError> {
        let (path, bytes) = self.read_bytes(path)?;
        let text = decode(&bytes).into_owned();
        Ok(TextFile { path, text })
    }

    /// Reads any file, and says where it was.
    pub fn read_bytes(&self, path: &str) -> Result<(PathBuf, Vec<u8>), FileError> {
        let path = self.find(path)?;
        match fs::read(&path) {
            Ok(bytes) => Ok((path, bytes)),
            Err(error) => Err(FileError {
                path,
                problem: FileProblem::Unreadable(error),
            }),
        }
    }
}

/// Everything with this path below a folder, the most exact one first.
fn below(folder: PathBuf, path: &str) -> Box<dyn Iterator<Item = PathBuf> + '_> {
    const SLASHES: [char; 2] = ['/', '\\'];
    let path = path.trim_start_matches(SLASHES);
    let (name, rest) = path.split_once(SLASHES).unwrap_or((path, ""));
    if name.is_empty() {
        return Box::new(iter::once(folder));
    }
    Box::new(spellings(folder, name).flat_map(|inside| below(inside, rest)))
}

/// The files and folders with this name in `folder`: first the one that is written in the
/// same way, then all others. No name leads out of the folder.
fn spellings(folder: PathBuf, name: &str) -> impl Iterator<Item = PathBuf> {
    // `..` is not the only way out. On Windows `C:` is one, too.
    let mut parts = Path::new(name).components();
    let is_inside = matches!(parts.next(), Some(Component::Normal(_)));
    let is_inside = is_inside && parts.next().is_none();
    let exact = Some(folder.join(name)).filter(|path| is_inside && path.exists());
    let found = exact.clone();
    let others = iter::once_with(move || {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut same: Vec<_> = entries
            .filter(|entry| entry.file_name().eq_ignore_ascii_case(name))
            .map(|entry| entry.path())
            .collect();
        // The order of a folder is not the same on all disks.
        same.sort();
        match found {
            // This disk makes no difference between the two ways to write it.
            Some(exact) if !same.contains(&exact) => Vec::new(),
            Some(exact) => same.into_iter().filter(|path| *path != exact).collect(),
            None => same,
        }
    });
    exact.into_iter().chain(others.flatten())
}
```

Next to the folder there are two more fields, for files and ships that other people add. Both are
empty until Volume 4, Chapter 10, and `find` then only looks into the folder itself.

`all` asks `below` for each folder. This function takes the first name of the path, looks for it,
and calls itself with the rest. The function `spellings` finds a name. First it tries the name as it
is written, which nearly always works and costs little. Only then does it read the folder and
compare without regard to case. Iterators are lazy, and `find` takes one item. So what is in
`once_with` does not even run if the first try leads to the file. `names` lists the files of a
folder, for example all bases on a planet, and `folders` its folders.

Three details have a reason:

- **`..` is refused**, and so is `C:`, which leads out on Windows. A scenario comes from the
  internet, from people you do not know. A file name in it must not lead out of the folder of the
  installation. Reading a wrong file would do little harm today. But the same function will be used
  for files that the program executes.
- **The candidates are sorted.** On Linux a folder can contain `Earth.cfg` *and* `earth.cfg`. The
  order in which a disk lists them is different from one computer to the next, and then the solar
  system would be, too.
- **The search goes on.** Somebody packs a folder `Config` and a folder `config` into one archive.
  On Windows they become one folder, on Linux two. If a file is not in the first, it may be in the
  second.

The second problem of old files is their letters. In a text file, *é* is a number, and which number
depends on when and where the file was written. New files use UTF-8. Old ones from Windows use a
table that is called code page 1252:

```rust
/// The text of a file. New files are in UTF-8, old ones in the code page 1252 of Windows.
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    /// What Windows has where Latin-1 has control characters. Five places are empty.
    const WINDOWS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}',
        'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›',
        'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    // Some editors put an invisible mark in front of UTF-8.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    str::from_utf8(bytes).map_or_else(
        |_| {
            let letters = bytes.iter().map(|&byte| match byte {
                0x80..=0x9f => WINDOWS[usize::from(byte - 0x80)],
                _ => char::from(byte),
            });
            Cow::Owned(letters.collect())
        },
        Cow::Borrowed,
    )
}
```

This works because UTF-8 is a picky format. Text in the old table that contains an *é* or a *ü* is
almost never valid UTF-8 by accident. So we try the picky one first. `Cow` means "clone on write".
The usual case costs nothing, since the bytes *are* the text, and only an old file needs a new
`String`.

> [!NOTE]
> The files of the original's repository are all in UTF-8 today, three of them with a letter outside
> of ASCII. The old ones are on the disks of people who have collected add-ons since 2001.

## The solar system

Now the reader gets its first customer. The file of the system is a list of names:

```text
Star1 = Sun
Planet1 = Mercury
Planet2 = Venus
Planet3 = Earth
Earth:Moon1 = Moon
```

The keys contain a tree. `Earth:Moon1` is the first moon of the Earth, and `Earth:Moon1:Moon1` would
be a moon of the Moon. We store this tree as a list in which every body knows the place of its
parent:

```rust
/// All bodies of a planetary system. A parent comes before its children.
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    /// The name of the system.
    pub name: String,
    /// The Sun, the planets and the moons.
    pub bodies: Vec<CelestialBody>,
}

/// A star, a planet or a moon, as its file describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct CelestialBody {
    /// The name.
    pub name: String,
    /// The body that it goes around, as an index into [`System::bodies`].
    pub parent: Option<usize>,
    /// The mass, in kilograms.
    pub mass: f64,
    /// The mean radius, in meters.
    pub radius: f64,
    /// Where its place in the sky comes from.
    pub orbit: OrbitSource,
    /// How it turns.
    pub spin: Spin,
    /// How far it is from being a ball.
    pub shape: Shape,
    /// What is known about its air.
    pub air: AirSource,
    /// The heights of its ground, if there are any.
    pub relief: Option<Arc<Relief>>,
}
```

A C++ programmer would use pointers from the planet to its moons and back, and so does the original.
In Rust two values cannot own each other, and an index into a list is the usual replacement. It is
also what we need later: in Chapter 16 the list becomes a set of entities.

There is a promise in the comment: *a parent comes before its children*. The function that reads the
system keeps it, because it adds a body before it looks for its moons. (`without_air` takes two
things away again that the first two volumes do not use: the air of the planets and the heights of
their mountains.)

```rust
impl System {
    /// The same system, but all its planets have lost their air and their mountains.
    /// The first two volumes of the book compute with it.
    pub fn without_air(mut self) -> Self {
        for body in &mut self.bodies {
            body.air = AirSource::default();
            body.relief = None;
        }
        self
    }

    /// Reads a system, such as `Sol`, and all its bodies. C++: `PlanetarySystem::Read`.
    pub fn read(installation: &Installation, name: &str) -> Result<Self, FileError> {
        let file = installation.read(&format!("Config/{name}.cfg"))?;
        let config = Config::parse(&file.text);
        let mut system = Self {
            name: config
                .get("Name")
                .map_or(name, |item| item.value)
                .to_owned(),
            bodies: Vec::new(),
        };
        system.add_all(installation, &config, "Star", None)?;
        let sun = (!system.bodies.is_empty()).then_some(0);
        if sun.is_none() {
            return Err(FileError {
                path: file.path,
                problem: FileProblem::Without("Star1"),
            });
        }
        system.add_all(installation, &config, "Planet", sun)?;
        Ok(system)
    }

    /// Adds the bodies `Planet1`, `Planet2` ... with their moons, `Earth:Moon1` ...,
    /// and the moons of those, `Earth:Moon1:Moon1` ..., until a number is missing.
    fn add_all(
        &mut self,
        installation: &Installation,
        config: &Config,
        kind: &str,
        parent: Option<usize>,
    ) -> Result<(), FileError> {
        for number in 1.. {
            let key = format!("{kind}{number}");
            let Some(item) = config.get(&key) else { break };
            let index = self.bodies.len();
            let body = CelestialBody::read(installation, item.value, parent)?;
            // Moons are listed with the name of their planet, and moons of moons with the
            // key of theirs.
            let owner = if kind == "Planet" {
                body.name.clone()
            } else {
                key
            };
            self.bodies.push(body);
            if kind != "Star" {
                self.add_all(
                    installation,
                    config,
                    &format!("{owner}:Moon"),
                    Some(index),
                )?;
            }
        }
        Ok(())
    }

    /// The place of a body in the list, by its name.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.bodies
            .iter()
            .position(|body| body.name.eq_ignore_ascii_case(name))
    }
}
```

This promise will save us work in Chapter 12. The position of the Moon is relative to the Earth, and
the Earth's to the Sun. If we compute the positions in the order of the list, the parent is always
ready.

What a body's file says is translated into typed values: where its orbit comes from, how it turns,
how it differs from a ball. The next five chapters use them one after the other. Here is the first
group:

```rust
/// What the file says about the orbit of a body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrbitSource {
    /// The orbital theory by its name, which in the original is a DLL.
    pub theory: Option<String>,
    /// The error that the theory may make. Without a value it is up to the theory.
    pub error_limit: Option<f64>,
    /// How many seconds apart the theory is asked; in between, a curve will do.
    pub sampling_interval: Option<f64>,
    /// Files from which the theory reads, and in them the names of the body and of the
    /// point from which it is seen. Only the theory `spice` needs them.
    pub kernels: Vec<String>,
    /// See `kernels`.
    pub target: Option<[String; 2]>,
    /// A mean orbit.
    pub elements: Option<EpochElements>,
    /// Whether the mean orbit is all there is.
    pub elliptic: bool,
}

/// Elements and the date for which they hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EpochElements {
    /// The six numbers.
    pub elements: Elements,
    /// The date, as a Modified Julian Date.
    pub epoch: f64,
    /// Whether the reference plane is the equator of the parent. Otherwise it is the
    /// ecliptic.
    pub parent_equator: bool,
}
```

`Module` names a DLL, a piece of a Windows program. We cannot run it. But we can write in Rust what
it computes, and choose it by its name. That is the subject of the next two chapters. The fields
`kernels` and `target` stay empty until Volume 4, where the planets come from NASA's files.

## Ships in a scenario

A scenario uses the same lists, but inside them there is no equals sign. A line is a word and what
follows:

```text
BEGIN_SHIPS
ISS:ProjectAlpha_ISS
  STATUS Orbiting Earth
  ELEMENTS 6734918.9 0.00090 74.51300 169.03400 328.27205 361.47656 51982.10678799
  ...
END
END_SHIPS
```

`ELEMENTS` are the six numbers of Chapter 7, with angles in degrees, and a date. Other ships have
`RPOS` and `RVEL`, the state vector of Chapter 5. The file can say one thing or the other, and not
both. In Rust this is an `enum`:

```rust
/// The beginning of a flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scenario {
    /// The name of the planetary system.
    pub system: Option<String>,
    /// The date, as a Modified Julian Date. Without one, the flight begins now.
    pub date: Option<f64>,
    /// The ships, in the order of the file.
    pub ships: Vec<Ship>,
    /// The name of the ship in which the pilot sits. C++: `Orbiter::g_focusobj`.
    pub focus: Option<String>,
    /// The script that runs during the flight, as a path in the folder `Script` without
    /// `.lua`. C++: `State::Script`.
    pub script: Option<String>,
}

/// A ship at the beginning.
#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    /// The name.
    pub name: String,
    /// The class; the name again, if the file does not say it.
    pub class: String,
    /// Where it is.
    pub place: Whereabouts,
    /// The ships to which it is docked or attached.
    pub partners: Vec<String>,
    /// Everything else that the file says about it.
    pub notes: Notes,
}

/// Where a ship is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Whereabouts {
    /// The file does not say it.
    #[default]
    Unknown,
    /// On the ground.
    Landed {
        /// The name of the body.
        body: String,
        /// The place on it.
        spot: Spot,
    },
    /// In space, near a body.
    Orbiting {
        /// The name of the body.
        body: String,
        /// The place relative to it, in the axes of the ecliptic. A docked ship may leave
        /// this out: it is where the other ship is.
        relative: Option<Relative>,
    },
}

/// A place in space relative to a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Relative {
    /// `RPOS` and `RVEL`.
    State(StateVector),
    /// `ELEMENTS`.
    Orbit(EpochElements),
}
```

`Option<Relative>` looks like a detail, and it is the result of a failed test. The first version did
not have it, because every ship in orbit has a position. Then the test over all files found the
Delta-glider `GL-02` in *Docked at ISS*, which has none. It is docked, and its place is where the
station is. The type now says what the files say.

To get the ships out of the list, we split it at every `END`:

```rust
/// Every ship begins with a line `Name:Class` and ends with `END`.
fn ships(lines: &[Line]) -> Result<Vec<Ship>, Mistake> {
    lines
        .split(|line| line.is("END"))
        .filter_map(|block| block.split_first())
        .map(|(first, rest)| {
            let (name, class) = first
                .text
                .split_once(':')
                .unwrap_or((first.text, first.text));
            let place = rest
                .iter()
                .try_fold(Whereabouts::default(), |place, line| {
                    place.with(line.entry())
                })?;
            Ok(Ship {
                name: name.trim().to_owned(),
                class: class.trim().to_owned(),
                place,
                partners: rest
                    .iter()
                    .flat_map(|line| partners(line.entry()))
                    .collect(),
                notes: rest
                    .iter()
                    .filter(|line| !line.is_about_places())
                    .map(|line| line.entry())
                    .collect(),
            })
        })
        .collect()
}
```

`collect` into a `Result<Vec<Ship>, Mistake>` ends at the first mistake and returns it. `partners`
finds the names of the ships to which this one is docked, and Chapter 19 will ask them for the place
of `GL-02`. Everything else in the block, such as tanks and engines, goes into the `notes`: a list
of words, each with the rest of its line. Nobody reads them in this volume. They wait for the
chapters that know what a tank is.

## At work

`ch10_config` first counts what is special about the original's files:

```sh
cargo run --release -p volume-1 --example ch10_config
```

```text
137 files .cfg with 12916 lines
    2 with letters that are not ASCII
    4 with END_PARSE
   14 with invisible spaces at the end of a line
152 files .scn with 13912 lines
    1 with letters that are not ASCII
    0 with END_PARSE
   13 with invisible spaces at the end of a line
```

Then it reads the solar system. The tree comes from the list with a function that calls itself for
every body whose parent is the current one:

```rust
/// Prints a body and everything that goes around it.
fn print_tree(system: &System, index: usize, depth: usize) {
    let body = &system.bodies[index];
    let source = match (&body.orbit.theory, &body.orbit.elements) {
        (Some(theory), _) => theory.as_str(),
        (None, Some(_)) => "six numbers",
        (None, None) => "nothing",
    };
    let name = format!("{:indent$}{}", "", body.name, indent = 2 * depth);
    println!(
        "{name:<14}{:>10.3e} kg {:>9.1} km  {source}",
        body.mass,
        body.radius / 1e3
    );
    for (child, body) in system.bodies.iter().enumerate() {
        if body.parent == Some(index) {
            print_tree(system, child, depth + 1);
        }
    }
}
```

```text
Sun             1.989e30 kg  696000.0 km  Sun
  Mercury       3.302e23 kg    2439.4 km  Mercury
  Venus         4.869e24 kg    6051.8 km  Venus
  Earth         5.974e24 kg    6371.0 km  Earth
    Moon        7.348e22 kg    1738.0 km  Moon
  Mars          6.419e23 kg    3390.0 km  Mars
    Phobos      1.080e16 kg      11.1 km  Phobos
    Deimos      1.800e15 kg       6.5 km  Deimos
  Vesta         2.591e20 kg     261.6 km  six numbers
  Jupiter       1.899e27 kg   69911.0 km  Jupiter
    Io          8.933e22 kg    1821.0 km  Io
    Europa      4.797e22 kg    1565.0 km  Europa
    Ganymede    1.482e23 kg    2634.0 km  Ganymede
    Callisto    1.076e23 kg    2403.0 km  Callisto
  Saturn        5.685e26 kg   58232.0 km  Saturn
    Mimas       3.800e19 kg     196.0 km  Mimas
    Enceladus   7.300e19 kg     249.0 km  Enceladus
    Tethys      6.220e20 kg     530.0 km  Tethys
    Dione       1.050e21 kg     560.0 km  Dione
    Rhea        2.490e21 kg     764.0 km  Rhea
    Titan       1.350e23 kg    2575.0 km  Titan
    Hyperion    1.770e19 kg     143.0 km  six numbers
    Iapetus     1.600e21 kg     730.0 km  Iapetus
  Uranus        8.683e25 kg   25362.0 km  Uranus
    Miranda     6.330e19 kg     235.8 km  Miranda
    Ariel       1.270e21 kg     578.9 km  Ariel
    Umbriel     1.270e21 kg     584.7 km  Umbriel
    Titania     3.490e21 kg     788.9 km  Titania
    Oberon      3.030e21 kg     761.4 km  Oberon
  Neptune       1.025e26 kg   24624.0 km  Neptune
    Triton      2.140e22 kg    1352.5 km  six numbers
    Proteus     2.346e19 kg     200.0 km  six numbers
    Nereid      1.317e19 kg     165.0 km  six numbers
```

33 bodies. The last column says where the position comes from. "Six numbers" means a mean orbit in
the file. The other names are DLLs. The planets, our Moon, the large moons of Jupiter and most moons
of Saturn have one whose source code is in the original's repository, and we will port them.

For eight moons this is not so: Phobos and Deimos, the five moons of Uranus and Triton have a DLL,
and nobody has the source. The DLLs are for 32-bit processors, and a modern 64-bit Orbiter cannot
load them either. It writes a warning into its log and uses the six numbers from the file. We do the
same, without the warning. (Triton's file has given up: the line with its DLL is only a comment.)

Finally the ships of two flights:

```text
scenarios\demo\TODAY.scn, now
  ISS       ProjectAlpha_ISS  semi-major axis 6735 km, Earth
  Mir       Mir               semi-major axis 6671 km, Earth
  Luna-OB1  Wheel             semi-major axis 2238 km, Moon
  GL-01     DeltaGlider       on the ground, Earth
  GL-02     DeltaGlider       on the ground, Mars
  SH-01     ShuttleA          on the ground, Earth
Scenarios/Demo/Docked at ISS.scn, MJD 51982.0290
  ISS       ProjectAlpha_ISS  semi-major axis 6735 km, Earth
  Mir       Mir               semi-major axis 6671 km, Earth
  Luna-OB1  Wheel             semi-major axis 2238 km, Moon
  GL-01     DeltaGlider       on the ground, Earth
  GL-02     DeltaGlider       docked, Earth
  SH-01     ShuttleA          on the ground, Moon
```

The first path is written in the wrong case and with backslashes, on purpose. The flight has no
date: it takes place now. The second one begins on March 14, 2001.

And this is what happens with a broken file:

```text
Ok(Some(6371.0))
line 3: `Mass = heavy`: expected a number
Missing
```

## How we know

- **The numbers.** The oracle has given 23 texts to the real `sscanf`, among them `2e+`, `.5`, `--1`
  and `5067034.512,[s]`. Our iterator finds the same numbers in all of them.
- **All files.** Two tests read the complete installation. One reads the solar system and checks
  that every body has a mass, a radius, a parent that comes before it, and something that says where
  it is. The other reads all 152 scenarios and looks up the body of every ship. It found the docked
  glider, and three flights whose date is `MJD` without a number.
- **The catalogue.** The table of bodies from Chapter 1 has the same masses, radii and periods as
  the files.

These tests need the files of the original, so they do not run by themselves. They are marked with
`#[ignore]` and a reason, and run with

```sh
cargo test -p orbiter-core -- --ignored
```

## What it leaves out

- **Misspelled keys.** `Obliqity = 0.4` is a valid item that nobody asks for. Neither the original
  nor our reader says anything. Exercise 2 does.
- **Most of the content.** Colors, clouds, surface bases, radio beacons: we read a value when we
  have a use for it.
- **Writing.** A scenario can be saved, and nothing that the reader did not understand may get lost.
  That is a different design, and it waits until Chapter 19.

## Summary

- Orbiter's text files consist of items, lists and comments. A scenario names a system, the system
  names bodies, and a body names the theory that moves it.
- The rules of an undocumented format are what the old program does, including the longest beginning
  of a value that is a number.
- `Config<'a>` borrows the text and copies nothing. Because every item remembers its line, errors
  can name it.
- "Missing" and "wrong" are different answers. `Result<Option<T>, Mistake>` keeps them apart, where
  the original does not.
- File names are found without regard to case, never outside of the installation, and in an order
  that does not depend on the disk.
- A test over all real files finds what no imagined example contains.

## Exercises

1. What does the reader make of these values, a number or a mistake: `6371 km`, `6.371.000`,
   `1.4D3`, `-.5e-1x`, `,5` and `+-2`? Decide first, then let it answer. *Hint:* what is the longest
   beginning that is a number?
2. Write a function that takes a `Config` and a list of known keys, and returns the items with other
   keys. Try it on a file with `Obliqity = 0.5`. *Hint:* `items()` gives all items, and `Item::is`
   compares without regard to case.
3. Read the solar system and compute the mean density of every body. Which three are the lightest,
   which three the heaviest? The lightest one would float on water. *Hint:* a ball has the volume
   $\tfrac{4}{3}\pi R^3$.
4. The file of Jupiter says `SidRotPeriod = 13500.3`, and in a comment `35729.685`, which is right.
   A synchronous orbit has the same period as the planet. How high above the clouds is it with
   either number? *Hint:* solve $T = 2\pi\sqrt{a^3/\mu}$ for $a$.
5. Read `Scenarios/Demo/Today.scn` and print, for every ship with `ELEMENTS`, its mean height and
   its period. *Hint:* `Orbit::new` wants the elements and $\mu$, and `Orbit::period` returns an
   `Option`. Why?
6. Can a broken `Sol.cfg` send `System::read` into an endless recursion, for example with
   `Earth:Moon1 = Earth`? *Hint:* which key does the next call look for?
