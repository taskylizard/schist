mod cli;
mod grid;
mod mapper;
mod output;
mod raster;

use std::error::Error;
use std::io;

use clap::Parser;
use cli::Cli;

const DEFAULT_WIDTH: u16 = 80;
const DEFAULT_HEIGHT: u16 = 40;
const CHARACTER_ASPECT_RATIO: f32 = 2.0;
const OVERSAMPLE: u32 = 3;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let charset = mapper::Charset::from_options(cli.charset, cli.chars.as_deref())?;
    let document = raster::load(&cli.input)?;
    let (width, height) = resolve_output_size(&cli, document.size())?;
    let pixmap = raster::render(&document, width, height, OVERSAMPLE, CHARACTER_ASPECT_RATIO)?;
    let samples = grid::sample_grid(&pixmap, width, height);
    let cells = mapper::map_samples(&samples, &charset, cli.invert);
    let ascii = if cli.no_color || cli.output.is_some() {
        output::render_text(&cells, width)
    } else {
        let colors: Vec<_> = samples.iter().map(|sample| sample.color).collect();
        output::render_ansi_text(&cells, &colors, width)
    };
    output::write(cli.output.as_deref(), &ascii)?;
    Ok(())
}

fn resolve_output_size(cli: &Cli, svg_size: (f32, f32)) -> Result<(u16, u16), Box<dyn Error>> {
    let (svg_width, svg_height) = svg_size;
    if svg_width <= 0.0 || svg_height <= 0.0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "SVG has zero size").into());
    }

    match (cli.width, cli.height) {
        (Some(width), Some(height)) => Ok((width, height)),
        (Some(width), None) => Ok((width, scaled_height(svg_width, svg_height, width))),
        (None, Some(height)) => Ok((scaled_width(svg_width, svg_height, height), height)),
        (None, None) => fit_to_terminal(svg_width, svg_height),
    }
}

fn fit_to_terminal(svg_width: f32, svg_height: f32) -> Result<(u16, u16), Box<dyn Error>> {
    let (terminal_width, terminal_height) =
        cli::terminal_dimensions().unwrap_or((DEFAULT_WIDTH, DEFAULT_HEIGHT));
    let width_limited_height = scaled_height(svg_width, svg_height, terminal_width);

    if width_limited_height <= terminal_height {
        return Ok((terminal_width, width_limited_height));
    }

    let width = scaled_width(svg_width, svg_height, terminal_height);
    Ok((width.min(terminal_width).max(1), terminal_height.max(1)))
}

fn scaled_height(svg_width: f32, svg_height: f32, width: u16) -> u16 {
    let scaled = (width as f32 * svg_height) / (svg_width * CHARACTER_ASPECT_RATIO);
    scaled.round().max(1.0) as u16
}

fn scaled_width(svg_width: f32, svg_height: f32, height: u16) -> u16 {
    let scaled = (height as f32 * svg_width * CHARACTER_ASPECT_RATIO) / svg_height;
    scaled.round().max(1.0) as u16
}
