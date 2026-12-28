use image::{
    ImageFormat, Rgb, RgbImage,
    imageops::{FilterType, resize},
};
use nexus_stats_core::domain::Platform;
use std::io::Cursor;

pub(super) fn draw(platform: Platform) -> Vec<u8> {
    let raster = RgbImage::from_fn(256, 256, |x, y| {
        let x = f64::from(x) / 256.;
        let y = f64::from(y) / 256.;
        Rgb(match platform {
            Platform::Youtube => youtube(x, y),
            Platform::Tiktok => tiktok(x, y),
            Platform::Instagram => instagram(x, y),
        })
    });
    let mut bytes = Cursor::new(Vec::new());
    let icon = resize(&raster, 64, 64, FilterType::Lanczos3);
    if icon.write_to(&mut bytes, ImageFormat::Png).is_err() {
        return Vec::new();
    }
    bytes.into_inner()
}

fn youtube(x: f64, y: f64) -> [u8; 3] {
    let dx = (x - 0.5).abs();
    let dy = (y - 0.5).abs();
    if (0.39..0.67).contains(&x) && dy < (0.67 - x) * 0.58 {
        [255; 3]
    } else if (dx - 0.32).max(0.).hypot((dy - 0.18).max(0.)) < 0.13 {
        [255, 0, 0]
    } else {
        [14; 3]
    }
}

fn note(x: f64, y: f64) -> bool {
    let bowl = (x - 0.37).hypot(y - 0.65);
    let arc = (x - 0.82).hypot(y - 0.13);
    (0.53..0.66).contains(&x) && (0.13..0.65).contains(&y)
        || (0.08..0.21).contains(&bowl) && (x < 0.41 || y > 0.65)
        || (0.16..0.29).contains(&arc) && x < 0.82 && y >= 0.13
}

fn tiktok(x: f64, y: f64) -> [u8; 3] {
    if note(x, y) {
        [255; 3]
    } else if note(x + 0.035, y + 0.035) {
        [37, 244, 238]
    } else if note(x - 0.035, y - 0.035) {
        [254, 44, 85]
    } else {
        [0; 3]
    }
}

fn instagram(x: f64, y: f64) -> [u8; 3] {
    let dx = (x - 0.5).abs();
    let dy = (y - 0.5).abs();
    if (0.14..0.21).contains(&dx.hypot(dy))
        || (0.12..0.19).contains(&(dx - 0.18).max(0.).hypot((dy - 0.18).max(0.)))
        || (x - 0.71).hypot(y - 0.29) < 0.046
    {
        [255; 3]
    } else if y > x {
        [230, 58, 98]
    } else {
        [168, 49, 181]
    }
}
