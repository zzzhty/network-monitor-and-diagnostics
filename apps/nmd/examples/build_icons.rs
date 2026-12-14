//! Developer tool. Only an explicit run writes the committed icon set.
use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::{crop_imm, resize, FilterType::Lanczos3},
    ExtendedColorType, ImageFormat, RgbImage, Rgba, RgbaImage,
};
use std::{error::Error, fs, io::Cursor, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SIDE: u32 = 1024;
const ICNS: [(u32, &[u8; 4]); 6] = [
    (32, b"ic11"),
    (64, b"ic12"),
    (128, b"ic07"),
    (256, b"ic08"),
    (512, b"ic09"),
    (1024, b"ic10"),
];
const ICO: [u32; 6] = [16, 32, 48, 64, 128, 256];

fn master(source: &RgbImage) -> Result<RgbaImage> {
    if source.dimensions() != (SIDE, SIDE) {
        return Err("master must be 1024x1024".into());
    }
    let (mut left, mut top, mut right, mut bottom) = (SIDE, SIDE, 0, 0);
    for (x, y, p) in source.enumerate_pixels() {
        let [r, g, b] = p.0.map(u32::from);
        if (299 * r + 587 * g + 114 * b + 500) / 1000 > 12 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    // Drop the two-pixel fringe on each side of the near-black background.
    if right <= left + 4 || bottom <= top + 4 {
        return Err("no usable tile in master".into());
    }
    let tile = crop_imm(
        source,
        left + 2,
        top + 2,
        right - left - 4,
        bottom - top - 4,
    );
    let rgb = resize(&*tile, SIDE, SIDE, Lanczos3);
    let radius = (SIDE as f32 * 0.225).round() as u32;
    let distance = |x: u32| radius.saturating_sub(x.min(SIDE - 1 - x));
    Ok(RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let [r, g, b] = rgb.get_pixel(x, y).0;
        let inside = distance(x).pow(2) + distance(y).pow(2) <= radius.pow(2);
        if inside {
            Rgba([r, g, b, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    }))
}

fn png(image: &RgbaImage, side: u32) -> Result<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    if side == SIDE {
        image.write_to(&mut bytes, ImageFormat::Png)?;
    } else {
        let mut small = resize(image, side, side, Lanczos3);
        // The masked input uses premultiplied RGB. Undo it for PNG edges.
        for p in small.pixels_mut() {
            let a = u32::from(p[3]);
            if a != 0 && a != 255 {
                for v in &mut p.0[..3] {
                    *v = ((u32::from(*v) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        small.write_to(&mut bytes, ImageFormat::Png)?;
    }
    Ok(bytes.into_inner())
}

fn artifacts(source: &RgbImage) -> Result<Vec<(&'static str, Vec<u8>)>> {
    let image = master(source)?;
    let mut frames = Vec::new();
    let mut icns = b"icns\0\0\0\0".to_vec();
    let mut files = Vec::new();
    for size in [16, 32, 48, 64, 96, 128, 256, 512, 1024] {
        let data = png(&image, size)?;
        if let Some((_, tag)) = ICNS.iter().find(|(side, _)| *side == size) {
            icns.extend_from_slice(*tag);
            icns.extend_from_slice(&u32::try_from(data.len() + 8)?.to_be_bytes());
            icns.extend_from_slice(&data);
        }
        if ICO.contains(&size) {
            frames.push(IcoFrame::with_encoded(
                data.clone(),
                size,
                size,
                ExtendedColorType::Rgba8,
            )?);
        }
        match size {
            32 => files.push(("icon.png", data)),
            96 => files.push(("logo.png", data)),
            1024 => files.push(("icon-1024.png", data)),
            _ => {}
        }
    }
    let len = u32::try_from(icns.len())?;
    icns[4..8].copy_from_slice(&len.to_be_bytes());
    let mut ico = Vec::new();
    IcoEncoder::new(&mut ico).encode_images(&frames)?;
    files.push(("icon.icns", icns));
    files.push(("icon.ico", ico));
    Ok(files)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return Err("usage: build_icons MASTER.png".into());
    };
    let image = image::open(path)?.into_rgb8();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, data) in artifacts(&image)? {
        let target = if name == "logo.png" {
            root.join("web")
        } else {
            root.join("apps/desktop/src-tauri/icons")
        }
        .join(name);
        fs::write(&target, data)?;
        println!("wrote {}", target.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check_png(bytes: &[u8], side: u32) {
        let icon = image::load_from_memory(bytes).unwrap().into_rgba8();
        assert_eq!(icon.dimensions(), (side, side));
        assert_eq!(icon.get_pixel(0, 0)[3], 0);
        assert_eq!(icon.get_pixel(side / 2, side / 2).0, [64, 144, 192, 255]);
        assert!(icon.get_pixel(side / 2, 0)[3] > 240);
    }
    #[test]
    fn all_platform_sizes_use_the_cropped_tile_with_transparent_corners() {
        assert!(master(&RgbImage::new(1, 1)).is_err());
        let mut input = RgbImage::new(1024, 1024);
        assert!(master(&input).is_err());
        for y in 100..800 {
            for x in 50..950 {
                input.put_pixel(x, y, image::Rgb([64, 144, 192]));
            }
        }
        let files = artifacts(&input).unwrap();
        let get = |name| files.iter().find(|(n, _)| *n == name).unwrap().1.as_slice();
        for (name, side) in [("icon.png", 32), ("logo.png", 96), ("icon-1024.png", 1024)] {
            check_png(get(name), side);
        }
        let icns = get("icon.icns");
        let be = |b: &[u8]| u32::from_be_bytes(b.try_into().unwrap()) as usize;
        assert_eq!(&icns[..4], b"icns");
        assert_eq!(be(&icns[4..8]), icns.len());
        let mut cursor = 8;
        for (side, kind) in [
            (32, b"ic11"),
            (64, b"ic12"),
            (128, b"ic07"),
            (256, b"ic08"),
            (512, b"ic09"),
            (1024, b"ic10"),
        ] {
            assert_eq!(&icns[cursor..cursor + 4], kind);
            let end = cursor + be(&icns[cursor + 4..cursor + 8]);
            check_png(&icns[cursor + 8..end], side);
            cursor = end;
        }
        assert_eq!(cursor, icns.len());
        let ico = get("icon.ico");
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 6, 0]);
        let le = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap()) as usize;
        for (entry, side) in ico[6..].chunks_exact(16).zip([16, 32, 48, 64, 128, 256]) {
            let start = le(&entry[12..16]);
            check_png(&ico[start..start + le(&entry[8..12])], side);
        }
    }
}
