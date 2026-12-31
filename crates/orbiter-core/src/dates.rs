//! Dates: the calendar, the count of days, and the two times of a simulator.
//!
//! Port of: Src/Orbiter/Astro.h, Src/Orbiter/Astro.cpp
//! Not ported: `FloatStr`, `SciStr` and `DistStr`, which write numbers for the instruments
//!   (`units.rs`); `Obliquity`, which nobody calls; the frames (`frames.rs`)
//!
//! A date in the simulator is a Modified Julian Date, an `f64` that counts days since
//! midnight on 17 November 1858. It is in *terrestrial time*, the time of the planets. Only
//! what a person writes or reads is in UTC, and [`utc_to_tt`] and [`tt_to_utc`] lead from
//! one to the other.

use std::fmt;
use std::str::FromStr;

use crate::constants::{DAY, MJD_J2000};

// ANCHOR: date
/// A date and a time of day, as people write them.
///
/// Until 4 October 1582 the calendar is Julius Caesar's, from the next day on, which was
/// the 15th, Pope Gregory's. C++: `struct tm`, with other offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The year; 0 is 1 BC.
    pub year: i32,
    /// 1 to 12.
    pub month: i32,
    /// 1 to 31.
    pub day: i32,
    /// 0 to 23.
    pub hour: i32,
    /// 0 to 59.
    pub minute: i32,
    /// 0 to 59; a leap second cannot be written.
    pub second: i32,
}

impl Date {
    /// The day of the calendar reform, 15 October 1582, as a Modified Julian Date.
    const FIRST_GREGORIAN_DAY: i32 = -100_840;

    /// The beginning of a day.
    pub const fn new(year: i32, month: i32, day: i32) -> Self {
        Self {
            year,
            month,
            day,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }

    /// Another time on the same day.
    pub const fn at(self, hour: i32, minute: i32, second: i32) -> Self {
        Self {
            hour,
            minute,
            second,
            ..self
        }
    }
}
// ANCHOR_END: date

impl Date {
    // ANCHOR: count
    /// The number of this day, counted from 17 November 1858.
    const fn day_number(self) -> i32 {
        // The year begins in March, and the leap day is its last.
        let (year, month) = if self.month > 2 {
            (self.year, self.month - 3)
        } else {
            (self.year - 1, self.month + 9)
        };
        let is_julian = self.year < 1582
            || self.year == 1582
                && (self.month < 10 || self.month == 10 && self.day <= 4);
        let leap_days = if is_julian {
            year.div_euclid(4) - 2
        } else {
            year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400)
        };
        365 * year + leap_days + (153 * month + 2) / 5 + self.day - 678_882
    }

    /// The Modified Julian Date. C++: `date2mjd`.
    pub fn mjd(self) -> f64 {
        f64::from(self.day_number())
            + f64::from(self.hour) / 24.0
            + f64::from(self.minute) / 1440.0
            + f64::from(self.second) / DAY
    }
    // ANCHOR_END: count

    // ANCHOR: read
    /// The date at a Modified Julian Date, down to the second that has begun.
    /// C++: `mjddate`.
    // DIVERGES: the original cuts off fractions of a second, and shows a second too few
    // whenever the date was rounded down. It also counts the hours before 1858 backward.
    pub fn from_mjd(mjd: f64) -> Self {
        // An f64 of today's size holds a date to 0.6 µs. A second that is nearer than
        // that has begun.
        const RESOLUTION: f64 = 1e-6;
        let mut day = mjd.floor();
        let mut seconds = ((mjd - day) * DAY + RESOLUTION).floor();
        if seconds >= DAY {
            day += 1.0;
            seconds = 0.0;
        }
        let seconds = seconds as i32;
        Self::of_day(day as i32).at(seconds / 3600, seconds / 60 % 60, seconds % 60)
    }

    /// The inverse of [`Self::day_number`].
    fn of_day(number: i32) -> Self {
        // Days since 1 March of the year 0, in a calendar where every fourth year is a
        // leap year. The Gregorian calendar has left out some: put them back.
        let days = if number < Self::FIRST_GREGORIAN_DAY {
            number + 678_883
        } else {
            let days = number + 678_881;
            let centuries = (4 * days + 3).div_euclid(146_097);
            days + centuries - centuries.div_euclid(4)
        };
        let year = (4 * days + 3).div_euclid(1461);
        let day = days - (1461 * year).div_euclid(4);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        if month < 10 {
            Self::new(year, month + 3, day)
        } else {
            Self::new(year + 1, month - 9, day)
        }
    }
    // ANCHOR_END: read

    // ANCHOR: months
    /// The same day and time some months later, or earlier. If that month is too short,
    /// it is its last day.
    #[must_use]
    pub fn plus_months(self, months: i32) -> Self {
        let first = |months: i32| {
            let count = 12 * self.year + self.month - 1 + months;
            Self::new(count.div_euclid(12), count.rem_euclid(12) + 1, 1)
        };
        let (first, next) = (first(months), first(months + 1));
        let length = next.day_number() - first.day_number();
        Self {
            day: self.day.min(length),
            ..first.at(self.hour, self.minute, self.second)
        }
    }
    // ANCHOR_END: months

    /// The day of the week, 0 for Sunday.
    fn weekday(self) -> usize {
        // Day 0 was a Wednesday.
        (self.day_number() + 3).rem_euclid(7) as usize
    }
}

/// As the original writes it: `Sat Jan 01 12:00:00 2000`. C++: `DateStr`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
            "Nov", "Dec",
        ];
        let Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        } = *self;
        let weekday = DAYS[self.weekday()];
        let month = usize::try_from(month - 1)
            .ok()
            .and_then(|month| MONTHS.get(month))
            .unwrap_or(&"???");
        write!(
            f,
            "{weekday} {month} {day:02} {hour:02}:{minute:02}:{second:02} {year}"
        )
    }
}

// ANCHOR: parse
/// `2026-08-12`, or with a time `2026-08-12T17:46` and `2026-08-12T17:46:30`. A space may
/// stand for the `T`.
impl FromStr for Date {
    type Err = NotADate;

    fn from_str(text: &str) -> Result<Self, NotADate> {
        let numbers = |text: &str, sign| -> Result<Vec<i32>, _> {
            let numbers = text.split(sign).map(|part| part.parse::<u16>());
            numbers
                .map(|number| number.map(i32::from).map_err(|_| NotADate))
                .collect()
        };
        let (day, time) = text.split_once(['T', ' ']).unwrap_or((text, "00:00"));
        let date = match numbers(day, '-')?[..] {
            [year, month @ 1..=12, day @ 1..=31] => Self::new(year, month, day),
            _ => return Err(NotADate),
        };
        // The 30th of February would count as the 2nd of March, or as the 1st.
        if Self::of_day(date.day_number()) != date {
            return Err(NotADate);
        }
        match numbers(time, ':')?[..] {
            [hour @ 0..24, minute @ 0..60] => Ok(date.at(hour, minute, 0)),
            [hour @ 0..24, minute @ 0..60, second @ 0..60] => {
                Ok(date.at(hour, minute, second))
            }
            _ => Err(NotADate),
        }
    }
}

/// A text is not a date such as `2026-08-12T17:46`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotADate;

impl fmt::Display for NotADate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a date such as 2026-08-12 or 2026-08-12T17:46")
    }
}

impl std::error::Error for NotADate {}
// ANCHOR_END: parse

// ANCHOR: leap
/// How many seconds atomic time is ahead of UTC, from the beginning of a month on.
///
/// Source: the International Earth Rotation and Reference Systems Service, Bulletin C 72
/// of July 2026. The table is complete: Resolution 5 of the General Conference on Weights
/// and Measures of 2026 ends the leap seconds on 20 May 2027.
const LEAP_SECONDS: [(i32, i32, i32); 28] = [
    (1972, 1, 10),
    (1972, 7, 11),
    (1973, 1, 12),
    (1974, 1, 13),
    (1975, 1, 14),
    (1976, 1, 15),
    (1977, 1, 16),
    (1978, 1, 17),
    (1979, 1, 18),
    (1980, 1, 19),
    (1981, 7, 20),
    (1982, 7, 21),
    (1983, 7, 22),
    (1985, 7, 23),
    (1988, 1, 24),
    (1990, 1, 25),
    (1991, 1, 26),
    (1992, 7, 27),
    (1993, 7, 28),
    (1994, 7, 29),
    (1996, 1, 30),
    (1997, 7, 31),
    (1999, 1, 32),
    (2006, 1, 33),
    (2009, 1, 34),
    (2012, 7, 35),
    (2015, 7, 36),
    (2017, 1, 37),
];
// ANCHOR_END: leap

// ANCHOR: scales
/// The seconds from atomic time to terrestrial time, fixed when atomic clocks took over.
const TT_MINUS_TAI: f64 = 32.184;

/// The seconds by which terrestrial time is ahead of UTC at the UTC date `utc`.
///
/// Before 1972, UTC had no leap seconds but steps of other sizes; the value of 1972
/// stands in for them.
// DIVERGES: the original adds 66.184 s, the difference of 2009 to 2012, to any date.
pub fn tt_minus_utc(utc: f64) -> f64 {
    let begun = LEAP_SECONDS
        .partition_point(|&(year, month, _)| Date::new(year, month, 1).mjd() <= utc);
    let (_, _, tai_minus_utc) = LEAP_SECONDS[begun.saturating_sub(1)];
    f64::from(tai_minus_utc) + TT_MINUS_TAI
}

/// From a date on the clock on the wall to one that the planets follow.
pub fn utc_to_tt(utc: f64) -> f64 {
    utc + tt_minus_utc(utc) / DAY
}

/// From the time of the planets to that on the wall.
pub fn tt_to_utc(tt: f64) -> f64 {
    // The table is in UTC, so the first guess may be on the wrong side of a leap second.
    let guess = tt - tt_minus_utc(tt) / DAY;
    tt - tt_minus_utc(guess) / DAY
}

/// The UTC date of a computer's clock, which counts seconds since the beginning of 1970
/// and leaves leap seconds out. C++: `MJD (time_t t)`.
pub fn unix_to_utc(seconds: f64) -> f64 {
    /// 1 January 1970.
    const UNIX_EPOCH: f64 = 40_587.0;
    UNIX_EPOCH + seconds / DAY
}
// ANCHOR_END: scales

/// The centuries of 36,525 days since J2000, the clock of the theories of planets.
/// C++: `MJD2JC`.
pub fn julian_centuries(mjd: f64) -> f64 {
    (mjd - MJD_J2000) / 36_525.0
}

/// A date as a year with a fraction, such as 2000.0. C++: `MJD2Jepoch`.
pub fn julian_epoch(mjd: f64) -> f64 {
    2000.0 + (mjd - MJD_J2000) / 365.25
}

/// The date of a year with a fraction, as in the line `Date JE 2026.5` of a scenario.
/// C++: `Jepoch2MJD`.
pub fn epoch_to_mjd(year: f64) -> f64 {
    (year - 2000.0) * 365.25 + MJD_J2000
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{Value, assert_close, cases, number, section};

    use super::*;

    fn whole(value: &Value) -> i32 {
        number(value) as i32
    }

    fn date(case: &Value) -> Date {
        let [year, month, day] = ["y", "mo", "d"].map(|key| whole(&case[key]));
        let [hour, minute, second] = ["h", "mi", "s"].map(|key| whole(&case[key]));
        Date::new(year, month, day).at(hour, minute, second)
    }

    #[test]
    fn a_month_later_is_the_same_day_or_the_last_one() {
        let date = Date::new(2027, 1, 31).at(17, 46, 30);
        assert_eq!(date.plus_months(1), Date::new(2027, 2, 28).at(17, 46, 30));
        assert_eq!(date.plus_months(13), Date::new(2028, 2, 29).at(17, 46, 30));
        assert_eq!(date.plus_months(-1), Date::new(2026, 12, 31).at(17, 46, 30));
        assert_eq!(
            date.plus_months(-25),
            Date::new(2024, 12, 31).at(17, 46, 30)
        );
    }

    #[test]
    fn a_date_can_be_read() {
        let day = Date::new(2026, 8, 12);
        for (text, date) in [
            ("2026-08-12", day),
            ("2026-8-12T17:46", day.at(17, 46, 0)),
            ("2026-08-12 17:46:30", day.at(17, 46, 30)),
        ] {
            assert_eq!(text.parse(), Ok(date));
        }
        for text in [
            "",
            "today",
            "2026-13-01",
            "2026-02-29",
            "1582-10-10",
            "2026-08",
            "2026-08-12T24:00",
            "1-1-1T1",
        ] {
            assert_eq!(text.parse::<Date>(), Err(NotADate), "{text}");
        }
    }

    #[test]
    fn days_are_counted_as_in_the_original() {
        for case in cases(&section("math", "astro")["dates"]) {
            assert_close(date(case).mjd(), number(&case["mjd"]), 1e-15);
        }
    }

    #[test]
    fn dates_are_read_as_in_the_original() {
        for case in cases(&section("math", "astro")["mjddates"]) {
            let mjd = number(&case["mjd"]);
            let read = Date::from_mjd(mjd);
            if mjd < 0.0 {
                // The original says 3 March, -12:00.
                assert_eq!(date(case), Date::new(1448, 3, 3).at(-12, 0, 0));
                assert_eq!(read, Date::new(1448, 3, 2).at(12, 0, 0));
            } else {
                assert_eq!(read, date(case));
                assert_eq!(Some(read.to_string().as_str()), case["datestr"].as_str());
            }
        }
    }

    #[test]
    fn epochs_are_those_of_the_original() {
        let astro = section("math", "astro");
        for case in cases(&astro["epochs"]) {
            let mjd = number(&case["mjd"]);
            assert_close(julian_epoch(mjd), number(&case["year"]), 0.0);
            assert_close(julian_centuries(mjd), number(&case["century"]), 0.0);
            let year = number(&case["year"]);
            assert_close(epoch_to_mjd(year), number(&case["mjd_of_year"]), 0.0);
        }
        assert_close(unix_to_utc(1e9), number(&astro["unix_1e9"]), 1e-15);
    }

    #[test]
    fn every_day_is_the_one_after_the_day_before() {
        // From the beginning of the Julian Date to the year 3000.
        let first = Date::new(-4712, 1, 1);
        assert_eq!(first.at(12, 0, 0).mjd(), -2_400_000.5);
        let days = first.day_number()..Date::new(3000, 1, 1).day_number();
        let mut yesterday = Date::of_day(days.start - 1);
        for number in days {
            let today = Date::of_day(number);
            assert_eq!(today.day_number(), number);
            let expected = match (today.month, today.day) {
                (1, 1) => (yesterday.year + 1, yesterday.month - 11),
                (_, 1) => (yesterday.year, yesterday.month + 1),
                _ => (yesterday.year, yesterday.month),
            };
            assert_eq!((today.year, today.month), expected);
            let is_reform = number == Date::FIRST_GREGORIAN_DAY;
            assert!(is_reform || today.day == 1 || today.day == yesterday.day + 1);
            yesterday = today;
        }
    }

    /// 619,000 days, compared with the original through a checksum (FNV-1a).
    #[test]
    fn seventeen_centuries_are_those_of_the_original() {
        let golden = &section("math", "astro")["calendar"];
        let hash = (whole(&golden["first"])..whole(&golden["last"]))
            .map(Date::of_day)
            .flat_map(|date| [date.day, date.month, date.year])
            .fold(14_695_981_039_346_656_037_u64, |hash, part| {
                (hash ^ u64::from(part.unsigned_abs())).wrapping_mul(1_099_511_628_211)
            });
        assert_eq!(
            Some(format!("{hash:016x}").as_str()),
            golden["hash"].as_str()
        );
    }

    /// The original loses 42,192 of them.
    #[test]
    fn no_second_of_a_day_is_lost() {
        let astro = section("math", "astro");
        assert_eq!(whole(&astro["lost_seconds"]), 42_192);
        let today = Date::new(2026, 12, 28);
        for second in 0..86_400 {
            let time = today.at(second / 3600, second / 60 % 60, second % 60);
            assert_eq!(Date::from_mjd(time.mjd()), time);
        }
    }

    /// The first column of the table of the IERS (`Leap_Second.dat`), which nobody on this
    /// side has computed.
    #[test]
    fn leap_seconds_come_on_the_days_of_the_iers() {
        const DAYS: [i32; 28] = [
            41_317, 41_499, 41_683, 42_048, 42_413, 42_778, 43_144, 43_509, 43_874,
            44_239, 44_786, 45_151, 45_516, 46_247, 47_161, 47_892, 48_257, 48_804,
            49_169, 49_534, 50_083, 50_630, 51_179, 53_736, 54_832, 56_109, 57_204,
            57_754,
        ];
        let table = LEAP_SECONDS.map(|(year, month, _)| Date::new(year, month, 1));
        assert_eq!(table.map(Date::day_number), DAYS);
        for (days, seconds) in DAYS.into_iter().zip(10..) {
            let expected = f64::from(seconds) + 32.184;
            assert_close(tt_minus_utc(f64::from(days)), expected, 0.0);
        }
        assert_close(tt_minus_utc(41_498.99), 42.184, 0.0);
    }

    #[test]
    fn the_original_was_right_from_2009_to_2012() {
        let original = number(&section("math", "constants")["utc_ct_diff"]);
        assert_close(tt_minus_utc(Date::new(2010, 6, 1).mjd()), original, 1e-15);
        assert_close(tt_minus_utc(Date::new(2026, 12, 28).mjd()), 69.184, 1e-15);
    }

    #[test]
    fn the_way_from_utc_to_the_planets_and_back() {
        let leap = Date::new(2017, 1, 1).mjd();
        for seconds in [-3600.0, -30.0, -1.5, 0.0, 1.0, 36.5, 100.0] {
            let utc = leap + seconds / DAY;
            assert!((tt_to_utc(utc_to_tt(utc)) - utc).abs() * DAY < 1e-5);
        }
    }
}
