// harness: run
//! Appendix D: the numbers of the answers to Chapter 14.

use orbiter_core::dice::Dice;
use volume_4::double::nearest;

// ANCHOR: archive
/// The name and the content of each file in an `ar` archive, such as a `.deb` package.
fn members(archive: &[u8]) -> Option<Vec<(&str, &[u8])>> {
    const HEAD: usize = 60;
    let mut rest = archive.strip_prefix(b"!<arch>\n")?;
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (head, content) = rest.split_at_checked(HEAD)?;
        let head = str::from_utf8(head).ok()?;
        let (name, size) = (head.get(..16)?.trim(), head.get(48..58)?.trim());
        let (content, after) = content.split_at_checked(size.parse().ok()?)?;
        found.push((name.trim_end_matches('/'), content));
        // Everything begins at an even place.
        rest = after.get(content.len() % 2..).unwrap_or_default();
    }
    Some(found)
}
// ANCHOR_END: archive

// ANCHOR: sine
/// A sine for numbers from 0 to 1 that needs only `+`, `*` and `/`.
fn sine(x: f64) -> f64 {
    let square = x * x;
    let powers = [17.0, 15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0];
    // x − x³/3! + x⁵/5! − ..., from the smallest term to the largest.
    let sum = powers
        .iter()
        .fold(0.0, |sum, n| -square / (n * (n - 1.0)) * (1.0 + sum));
    x + x * sum
}
// ANCHOR_END: sine

fn main() {
    println!("3. What is in an archive:");
    let parts = [
        ("debian-binary", "2.0\n"),
        ("odd", "abc"),
        ("last", "12345678"),
    ];
    let mut archive = b"!<arch>\n".to_vec();
    for (name, content) in parts {
        let size = content.len();
        let head = format!(
            "{name:16}{:<12}{:<6}{:<6}{:8}{size:<10}`\n",
            0, 0, 0, "100644"
        );
        archive.extend(head.bytes().chain(content.bytes()));
        archive.extend((size % 2 == 1).then_some(b'\n'));
    }
    for (name, content) in members(&archive).expect("an archive") {
        println!("   {name:14} {:2} bytes", content.len());
    }

    let texts = ["2.4", "2.17", "2.35"];
    let by_text = texts.iter().max().expect("three texts");
    let number =
        |text: &&str| -> Vec<u32> { text.split('.').flat_map(str::parse).collect() };
    let by_number = texts.into_iter().max_by_key(number).expect("three texts");
    println!("\n4. The newest as text: {by_text}, as numbers: {by_number}");

    let mut dice = Dice(14);
    let (mut wrong, mut furthest, mut sum) = (0_u32, 0, 0);
    for _ in 0..100_000 {
        let x = (dice.bits() >> 11) as f64 / 2_f64.powi(53);
        let ours = sine(x).to_bits();
        let away = ours.abs_diff(nearest(x)[0].to_bits());
        wrong += u32::from(away > 0);
        furthest = furthest.max(away);
        sum = Dice(sum ^ ours).bits();
    }
    let share = 100.0 * f64::from(wrong) / 100_000.0;
    println!("\n5. Our sine: {share:.1} % are not the nearest number,");
    println!("   by at most {furthest} in the last place, checksum {sum:016x}");
}
