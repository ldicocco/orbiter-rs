//! Files with samples, as every program can play them.
//!
//! New: the original only plays such files.

use std::io::{self, Seek, SeekFrom, Write};

// ANCHOR: wav
/// Writes samples into a file: 16 bits each, for the left and the right ear in turn.
#[derive(Debug)]
pub struct WavWriter<W: Write + Seek> {
    file: W,
    /// The number of bytes after the header. The header has no room for more than a `u32`:
    /// about six hours.
    length: u32,
}

impl<W: Write + Seek> WavWriter<W> {
    /// The length of everything before the samples, in bytes.
    const HEADER: u32 = 44;

    /// Begins a file with so many samples per second for each ear.
    pub fn new(mut file: W, rate: u32) -> io::Result<Self> {
        const EARS: u16 = 2;
        const BYTES: u16 = 2;
        file.write_all(b"RIFF\0\0\0\0WAVEfmt ")?;
        file.write_all(&16_u32.to_le_bytes())?;
        // Numbers without any compression.
        file.write_all(&1_u16.to_le_bytes())?;
        file.write_all(&EARS.to_le_bytes())?;
        file.write_all(&rate.to_le_bytes())?;
        file.write_all(&(rate * u32::from(EARS * BYTES)).to_le_bytes())?;
        file.write_all(&(EARS * BYTES).to_le_bytes())?;
        file.write_all(&(8 * BYTES).to_le_bytes())?;
        file.write_all(b"data\0\0\0\0")?;
        Ok(Self { file, length: 0 })
    }

    /// Adds samples from −1 to 1.
    pub fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        for sample in samples {
            let sample = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
            self.file.write_all(&sample.to_le_bytes())?;
            self.length = self.length.saturating_add(2);
        }
        Ok(())
    }

    /// Writes the two lengths into the header, which nobody knew before, and gives the file
    /// back.
    pub fn finish(mut self) -> io::Result<W> {
        let all = self.length.saturating_add(Self::HEADER - 8);
        let numbers = [(4, all), (40, self.length)];
        for (place, number) in numbers {
            self.file.seek(SeekFrom::Start(place))?;
            self.file.write_all(&number.to_le_bytes())?;
        }
        self.file.flush()?;
        Ok(self.file)
    }
}
// ANCHOR_END: wav

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn a_file_has_the_right_numbers_in_its_header() {
        let mut writer =
            WavWriter::new(Cursor::new(Vec::new()), 48_000).expect("a file");
        writer.write(&[0.0, 1.0]).expect("a file");
        writer.write(&[-1.0, 7.0]).expect("a file");
        let bytes = writer.finish().expect("a file").into_inner();
        let number = |place: usize| {
            let bytes = bytes[place..place + 4].try_into().expect("four bytes");
            u32::from_le_bytes(bytes)
        };
        assert_eq!(bytes.len(), 44 + 8);
        // After the first eight bytes, and after the header.
        assert_eq!([number(4), number(40)], [44, 8]);
        assert_eq!([number(24), number(28)], [48_000, 192_000]);
        let samples = bytes[44..].as_chunks::<2>().0.iter();
        let samples: Vec<_> = samples.map(|&two| i16::from_le_bytes(two)).collect();
        assert_eq!(samples, [0, i16::MAX, -i16::MAX, i16::MAX]);
    }

    #[test]
    fn a_long_file_has_the_largest_numbers() {
        let mut writer = WavWriter {
            file: Cursor::new(Vec::new()),
            length: u32::MAX - 1,
        };
        writer.write(&[0.0; 2]).expect("a file");
        let bytes = writer.finish().expect("a file").into_inner();
        assert_eq!([&bytes[4..8], &bytes[40..44]], [[0xff; 4]; 2]);
    }
}
