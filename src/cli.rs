use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueEnum};
use terminal_size::{Height, Width, terminal_size};

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum CharsetPreset {
    Ascii,
    Blocks,
    Dense,
    Minimal,
}

#[derive(Debug, Parser)]
#[command(
    author,
    version,
    about = "Convert svg images into fun ascii art",
    disable_help_flag = true
)]
pub struct Cli {
    /// Input SVG path
    pub input: PathBuf,

    /// Output width in characters
    #[arg(short, long)]
    pub width: Option<u16>,

    /// Output height in characters
    #[arg(short, long)]
    pub height: Option<u16>,

    /// Preset charset name
    #[arg(long, value_enum)]
    pub charset: Option<CharsetPreset>,

    /// Custom characters ordered from light to dark
    #[arg(long)]
    pub chars: Option<String>,

    /// Invert luminance mapping for light-background terminals
    #[arg(long)]
    pub invert: bool,

    /// Disable ANSI color output on stdout
    #[arg(long)]
    pub no_color: bool,

    /// Output file path
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Print help
    #[arg(long, action = ArgAction::Help, global = true)]
    pub help: Option<bool>,
}

pub fn terminal_dimensions() -> Option<(u16, u16)> {
    let (Width(width), Height(height)) = terminal_size()?;
    Some((width.max(1), height.max(1)))
}
