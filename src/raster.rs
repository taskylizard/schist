use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

pub struct SvgDocument {
    tree: usvg::Tree,
    size: (f32, f32),
}

impl SvgDocument {
    pub fn size(&self) -> (f32, f32) {
        self.size
    }
}

pub fn load(path: &Path) -> Result<SvgDocument, Box<dyn Error>> {
    let svg_data = std::fs::read(path)?;
    let mut options = usvg::Options {
        resources_dir: resource_dir(path),
        ..usvg::Options::default()
    };
    options.fontdb_mut().load_system_fonts();

    let tree = usvg::Tree::from_data(&svg_data, &options)?;
    let size = tree.size();

    Ok(SvgDocument {
        tree,
        size: (size.width(), size.height()),
    })
}

pub fn render(
    document: &SvgDocument,
    grid_width: u16,
    grid_height: u16,
    oversample: u32,
    character_aspect_ratio: f32,
) -> Result<Pixmap, Box<dyn Error>> {
    let pixel_width = u32::from(grid_width).saturating_mul(oversample).max(1);
    let pixel_height = ((f32::from(grid_height) * character_aspect_ratio) * oversample as f32)
        .round()
        .max(1.0) as u32;

    let mut pixmap = Pixmap::new(pixel_width, pixel_height)
        .ok_or_else(|| io::Error::other("failed to allocate pixmap"))?;

    let (svg_width, svg_height) = document.size;
    let transform = Transform::from_scale(
        pixel_width as f32 / svg_width,
        pixel_height as f32 / svg_height,
    );
    resvg::render(&document.tree, transform, &mut pixmap.as_mut());

    Ok(pixmap)
}

fn resource_dir(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path)
        .ok()
        .and_then(|absolute| absolute.parent().map(Path::to_path_buf))
}
