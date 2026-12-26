use image::imageops::FilterType;
use image::GenericImageView;

pub fn accent_from_image_bytes(bytes: &[u8]) -> Option<String> {
    let img = image::load_from_memory(bytes).ok()?;
    let thumb = img.resize_exact(64, 64, FilterType::Triangle);
    let mut best_score = -1.0_f32;
    let mut best = (34u8, 211, 238);

    for (_x, _y, pixel) in thumb.pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 128 {
            continue;
        }
        let rf = r as f32 / 255.0;
        let gf = g as f32 / 255.0;
        let bf = b as f32 / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let v = max;
        let s = if max <= 0.0 {
            0.0
        } else {
            (max - min) / max
        };
        if v < 0.12 || v > 0.98 || s < 0.15 {
            continue;
        }
        let score = s * 0.7 + v * 0.3;
        if score > best_score {
            best_score = score;
            best = (r, g, b);
        }
        if best_score > 0.85 {
            break;
        }
    }

    if best_score < 0.0 {
        return None;
    }
    Some(format!("#{:02x}{:02x}{:02x}", best.0, best.1, best.2))
}