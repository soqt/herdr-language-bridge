//! Rebuilds the app icons from the SVGs in assets/brand (macOS: uses iconutil).
//! Run: cargo run --example app_icon
//! Writes AppIcon.icns, which the macOS installer puts in the app bundle, and
//! app.ico, which build.rs embeds in the Windows executable.

#[cfg(target_os = "macos")]
fn main() {
    icons::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The icon builder needs macOS (iconutil).");
}

#[cfg(target_os = "macos")]
mod icons {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use resvg::tiny_skia::{Pixmap, Transform};
    use resvg::usvg;

    /// At this size and below, icon-small.svg's heavier drawing reads better.
    const SMALL: u32 = 32;
    /// Apple's grid: the tile is 824 px at (100, 100) of 1024.
    const CANVAS: f32 = 1024.;
    const TILE: f32 = 824.;
    const MARGIN: f32 = 100.;

    fn brand() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/brand")
    }

    /// The icon at `size` px. macOS keeps Apple's margin round the tile;
    /// Windows icons fill the image, so `full_bleed` crops to the tile.
    fn render(size: u32, full_bleed: bool) -> Pixmap {
        let name = if size <= SMALL { "icon-small.svg" } else { "icon.svg" };
        let data = std::fs::read(brand().join(name)).unwrap();
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).unwrap();
        let transform = if full_bleed {
            let scale = size as f32 / TILE;
            Transform::from_scale(scale, scale).pre_translate(-MARGIN, -MARGIN)
        } else {
            let scale = size as f32 / CANVAS;
            Transform::from_scale(scale, scale)
        };
        let mut pixmap = Pixmap::new(size, size).unwrap();
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        pixmap
    }

    fn icns(out: &Path) {
        let folder = tempfile::tempdir().unwrap();
        let set = folder.path().join("AppIcon.iconset");
        std::fs::create_dir(&set).unwrap();
        for points in [16, 32, 128, 256, 512] {
            for (scale, suffix) in [(1, ""), (2, "@2x")] {
                let file = set.join(format!("icon_{points}x{points}{suffix}.png"));
                render(points * scale, false).save_png(file).unwrap();
            }
        }
        let status = Command::new("iconutil").arg("-c").arg("icns").arg("-o").arg(out).arg(&set).status().unwrap();
        assert!(status.success(), "iconutil failed");
    }

    /// An .ico: 256 px as PNG, smaller sizes as 32-bit bitmaps, which every
    /// resource compiler and Windows version reads.
    fn ico(out: &Path) {
        let images: Vec<(u32, Vec<u8>)> =
            [16, 20, 24, 32, 40, 48, 64, 256].into_iter().map(|size| (size, ico_image(&render(size, true)))).collect();
        let mut file = Vec::new();
        for field in [0u16, 1, images.len() as u16] {
            file.extend(field.to_le_bytes());
        }
        let mut offset = 6 + 16 * images.len() as u32;
        for (size, data) in &images {
            // 0 stands for 256.
            let side = if *size >= 256 { 0 } else { *size as u8 };
            file.extend([side, side, 0, 0]);
            file.extend(1u16.to_le_bytes());
            file.extend(32u16.to_le_bytes());
            file.extend((data.len() as u32).to_le_bytes());
            file.extend(offset.to_le_bytes());
            offset += data.len() as u32;
        }
        for (_, data) in images {
            file.extend(data);
        }
        std::fs::write(out, file).unwrap();
    }

    fn ico_image(pixmap: &Pixmap) -> Vec<u8> {
        let size = pixmap.width();
        if size >= 256 {
            return pixmap.encode_png().unwrap();
        }
        let mask_row = size.div_ceil(32) as usize * 4;
        let mut colour = Vec::new();
        let mut mask = vec![0u8; mask_row * size as usize];
        // Rows run bottom-up, in BGRA with straight alpha; the AND mask marks
        // the fully transparent pixels for renderers that ignore alpha.
        for (row, y) in (0..size).rev().enumerate() {
            for x in 0..size {
                let c = pixmap.pixel(x, y).unwrap().demultiply();
                colour.extend([c.blue(), c.green(), c.red(), c.alpha()]);
                if c.alpha() == 0 {
                    mask[row * mask_row + x as usize / 8] |= 0x80 >> (x % 8);
                }
            }
        }
        let mut image = Vec::new();
        image.extend(40u32.to_le_bytes()); // BITMAPINFOHEADER
        image.extend((size as i32).to_le_bytes());
        image.extend((2 * size as i32).to_le_bytes()); // colour rows, then the mask
        image.extend(1u16.to_le_bytes());
        image.extend(32u16.to_le_bytes());
        image.extend(0u32.to_le_bytes()); // BI_RGB
        image.extend(((colour.len() + mask.len()) as u32).to_le_bytes());
        image.extend([0u8; 16]); // resolution and palette: unused
        image.extend(colour);
        image.extend(mask);
        image
    }

    pub fn main() {
        let brand = brand();
        icns(&brand.join("AppIcon.icns"));
        ico(&brand.join("app.ico"));
        for name in ["AppIcon.icns", "app.ico"] {
            println!("{}", brand.join(name).display());
        }
    }
}
