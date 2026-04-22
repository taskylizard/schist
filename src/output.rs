use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::grid::Rgb;

pub fn render_text(cells: &[char], width: u16) -> String {
    let width_usize = usize::from(width);
    let height = if width_usize == 0 {
        0
    } else {
        cells.len() / width_usize
    };
    let mut output = String::with_capacity(cells.len() + height);

    for row in cells.chunks(width_usize.max(1)) {
        for cell in row {
            output.push(*cell);
        }
        output.push('\n');
    }

    output
}

pub fn render_ansi_text(cells: &[char], colors: &[Rgb], width: u16) -> String {
    let width_usize = usize::from(width).max(1);
    let height = cells.len() / width_usize;
    let mut output = String::with_capacity(cells.len() * 24 + height * 8);
    let mut current_fg: Option<Rgb> = None;

    for (cell_row, color_row) in cells.chunks(width_usize).zip(colors.chunks(width_usize)) {
        for (&cell, &color) in cell_row.iter().zip(color_row) {
            if cell == ' ' {
                if current_fg.is_some() {
                    output.push_str("\x1b[0m");
                    current_fg = None;
                }
                output.push(' ');
                continue;
            }

            if current_fg != Some(color) {
                push_fg_color(&mut output, color);
                current_fg = Some(color);
            }

            output.push(cell);
        }

        if current_fg.is_some() {
            output.push_str("\x1b[0m");
            current_fg = None;
        }
        output.push('\n');
    }

    output
}

fn push_fg_color(output: &mut String, color: Rgb) {
    use std::fmt::Write as _;

    let _ = write!(
        output,
        "\x1b[38;2;{};{};{}m",
        color.red, color.green, color.blue
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_output_leaves_spaces_uncolored() {
        let rendered = render_ansi_text(
            &['@', ' ', '#'],
            &[
                Rgb {
                    red: 255,
                    green: 0,
                    blue: 0,
                },
                Rgb {
                    red: 0,
                    green: 255,
                    blue: 0,
                },
                Rgb {
                    red: 0,
                    green: 0,
                    blue: 255,
                },
            ],
            2,
        );

        assert!(rendered.contains("\x1b[38;2;255;0;0m@"));
        assert!(!rendered.contains("48;2;"));
        assert!(rendered.contains("\x1b[0m "));
        assert!(rendered.contains("\n\x1b[38;2;0;0;255m#\x1b[0m\n"));
    }
}

pub fn write(path: Option<&Path>, contents: &str) -> Result<(), Box<dyn Error>> {
    match path {
        Some(path) => {
            let file = File::create(path)?;
            let mut writer = BufWriter::new(file);
            writer.write_all(contents.as_bytes())?;
            writer.flush()?;
        }
        None => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            writer.write_all(contents.as_bytes())?;
            writer.flush()?;
        }
    }

    Ok(())
}
