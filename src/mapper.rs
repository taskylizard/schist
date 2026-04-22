use std::error::Error;
use std::io;

use crate::cli::CharsetPreset;
use crate::grid::CellSample;

const ASCII: &str = " .,:;i1tfLCG08@";
const BLOCKS: &str = " ░▒▓█";
const DENSE: &str = " .'`^\",:;Il!i~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";
const MINIMAL: &str = " .:#";

pub struct Charset {
    lut: Vec<char>,
}

impl Charset {
    pub fn from_options(
        preset: Option<CharsetPreset>,
        chars: Option<&str>,
    ) -> Result<Self, Box<dyn Error>> {
        let glyphs = match chars {
            Some(chars) => parse_chars(chars)?,
            None => preset_chars(preset.unwrap_or(CharsetPreset::Ascii)),
        };

        let lut = build_lut(&glyphs);
        Ok(Self { lut })
    }
}

pub fn map_samples(samples: &[CellSample], charset: &Charset, invert: bool) -> Vec<char> {
    let mut cells = Vec::with_capacity(samples.len());

    for sample in samples {
        let value = sample.luminance;
        let mapped = if invert { 1.0 - value } else { value }.clamp(0.0, 1.0);
        let index = (mapped * 255.0).round() as usize;
        cells.push(charset.lut[index]);
    }

    cells
}

fn parse_chars(chars: &str) -> Result<Vec<char>, Box<dyn Error>> {
    let glyphs: Vec<char> = chars.chars().collect();
    if glyphs.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "--chars cannot be empty").into());
    }

    Ok(glyphs)
}

fn preset_chars(preset: CharsetPreset) -> Vec<char> {
    match preset {
        CharsetPreset::Ascii => ASCII.chars().collect(),
        CharsetPreset::Blocks => BLOCKS.chars().collect(),
        CharsetPreset::Dense => DENSE.chars().collect(),
        CharsetPreset::Minimal => MINIMAL.chars().collect(),
    }
}

fn build_lut(glyphs: &[char]) -> Vec<char> {
    let max_index = glyphs.len() - 1;
    let mut lut = Vec::with_capacity(256);

    for value in 0..=255 {
        let normalized = value as f32 / 255.0;
        let glyph_index = (normalized * max_index as f32).round() as usize;
        lut.push(glyphs[glyph_index]);
    }

    lut
}
