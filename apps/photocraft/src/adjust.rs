//! Ajustes y filtros de imagen. Todas las funciones conservan el alfa.

use image::RgbaImage;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Adjustment {
    BrightnessContrast { brightness: f32, contrast: f32 },
    HueSaturation { hue: f32, saturation: f32, lightness: f32 },
    Blur { radius: f32 },
    Sharpen { amount: f32 },
    Posterize { levels: f32 },
    Threshold { level: f32 },
}

impl Adjustment {
    pub fn title(&self) -> &'static str {
        match self {
            Adjustment::BrightnessContrast { .. } => "Brillo y contraste",
            Adjustment::HueSaturation { .. } => "Tono y saturación",
            Adjustment::Blur { .. } => "Desenfoque",
            Adjustment::Sharpen { .. } => "Enfocar",
            Adjustment::Posterize { .. } => "Posterizar",
            Adjustment::Threshold { .. } => "Umbral",
        }
    }

    pub fn apply(&self, src: &RgbaImage) -> RgbaImage {
        match *self {
            Adjustment::BrightnessContrast { brightness, contrast } => brightness_contrast(src, brightness, contrast),
            Adjustment::HueSaturation { hue, saturation, lightness } => hue_saturation(src, hue, saturation, lightness),
            Adjustment::Blur { radius } => blur(src, radius.round() as u32),
            Adjustment::Sharpen { amount } => sharpen(src, amount),
            Adjustment::Posterize { levels } => posterize(src, levels.round() as u32),
            Adjustment::Threshold { level } => threshold(src, level.round() as u8),
        }
    }
}

fn map_rgb(src: &RgbaImage, f: impl Fn([f32; 3]) -> [f32; 3]) -> RgbaImage {
    let mut out = src.clone();
    for p in out.pixels_mut() {
        let c = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
        let r = f(c);
        for i in 0..3 {
            p[i] = (r[i] * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// brillo y contraste en -100..100.
pub fn brightness_contrast(src: &RgbaImage, brightness: f32, contrast: f32) -> RgbaImage {
    let b = brightness / 100.0;
    let c = (contrast / 100.0).clamp(-1.0, 0.99);
    let k = if c >= 0.0 { 1.0 / (1.0 - c) } else { 1.0 + c };
    map_rgb(src, |rgb| rgb.map(|v| ((v + b) - 0.5) * k + 0.5))
}

pub fn invert(src: &RgbaImage) -> RgbaImage {
    map_rgb(src, |rgb| rgb.map(|v| 1.0 - v))
}

pub fn grayscale(src: &RgbaImage) -> RgbaImage {
    map_rgb(src, |[r, g, b]| {
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        [l, l, l]
    })
}

pub fn sepia(src: &RgbaImage) -> RgbaImage {
    map_rgb(src, |[r, g, b]| {
        [
            0.393 * r + 0.769 * g + 0.189 * b,
            0.349 * r + 0.686 * g + 0.168 * b,
            0.272 * r + 0.534 * g + 0.131 * b,
        ]
    })
}

pub fn posterize(src: &RgbaImage, levels: u32) -> RgbaImage {
    let n = levels.clamp(2, 255) as f32 - 1.0;
    map_rgb(src, |rgb| rgb.map(|v| (v * n).round() / n))
}

pub fn threshold(src: &RgbaImage, level: u8) -> RgbaImage {
    let t = level as f32 / 255.0;
    map_rgb(src, |[r, g, b]| {
        let v = if 0.2126 * r + 0.7152 * g + 0.0722 * b >= t { 1.0 } else { 0.0 };
        [v, v, v]
    })
}

fn rgb_to_hsl([r, g, b]: [f32; 3]) -> [f32; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return [0.0, 0.0, l];
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, s, l]
}

fn hsl_to_rgb([h, s, l]: [f32; 3]) -> [f32; 3] {
    if s == 0.0 {
        return [l, l, l];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0)]
}

/// hue en grados (-180..180); saturación y luminosidad en -100..100.
pub fn hue_saturation(src: &RgbaImage, hue: f32, saturation: f32, lightness: f32) -> RgbaImage {
    let dh = hue / 360.0;
    let ds = saturation / 100.0;
    let dl = lightness / 100.0;
    map_rgb(src, |rgb| {
        let [h, s, l] = rgb_to_hsl(rgb);
        let s = if ds >= 0.0 { s + (1.0 - s) * ds } else { s * (1.0 + ds) };
        let l = if dl >= 0.0 { l + (1.0 - l) * dl } else { l * (1.0 + dl) };
        hsl_to_rgb([h + dh, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0)])
    })
}

/// Desenfoque gaussiano aproximado (tres pasadas de caja), con alfa premultiplicado.
pub fn blur(src: &RgbaImage, radius: u32) -> RgbaImage {
    if radius == 0 {
        return src.clone();
    }
    let (w, h) = (src.width() as usize, src.height() as usize);
    let mut buf: Vec<[f32; 4]> = src
        .pixels()
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
        })
        .collect();
    let r = radius as usize;
    let mut tmp = vec![[0f32; 4]; w * h];
    for _ in 0..3 {
        box_pass(&buf, &mut tmp, w, h, r, true);
        box_pass(&tmp, &mut buf, w, h, r, false);
    }
    let mut out = RgbaImage::new(w as u32, h as u32);
    for (p, v) in out.pixels_mut().zip(buf) {
        let a = v[3];
        let inv = if a > 0.0 { 255.0 / a } else { 0.0 };
        p.0 = [
            (v[0] * inv).round().clamp(0.0, 255.0) as u8,
            (v[1] * inv).round().clamp(0.0, 255.0) as u8,
            (v[2] * inv).round().clamp(0.0, 255.0) as u8,
            a.round().clamp(0.0, 255.0) as u8,
        ];
    }
    out
}

fn box_pass(src: &[[f32; 4]], dst: &mut [[f32; 4]], w: usize, h: usize, r: usize, horizontal: bool) {
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let idx = |line: usize, i: usize| if horizontal { line * w + i } else { i * w + line };
    let norm = 1.0 / (2 * r + 1) as f32;
    for line in 0..lines {
        let mut sum = [0f32; 4];
        // ventana inicial con los bordes repetidos
        for k in 0..=2 * r {
            let i = (k as isize - r as isize).clamp(0, len as isize - 1) as usize;
            let p = src[idx(line, i)];
            for c in 0..4 {
                sum[c] += p[c];
            }
        }
        for i in 0..len {
            dst[idx(line, i)] = sum.map(|v| v * norm);
            let out_i = (i as isize - r as isize).clamp(0, len as isize - 1) as usize;
            let in_i = (i + r + 1).min(len - 1);
            let (po, pi) = (src[idx(line, out_i)], src[idx(line, in_i)]);
            for c in 0..4 {
                sum[c] += pi[c] - po[c];
            }
        }
    }
}

/// Máscara de enfoque: amount en 0..300 (%).
pub fn sharpen(src: &RgbaImage, amount: f32) -> RgbaImage {
    let soft = blur(src, 1);
    let k = amount / 100.0;
    let mut out = src.clone();
    for (p, s) in out.pixels_mut().zip(soft.pixels()) {
        for c in 0..3 {
            let v = p[c] as f32 + (p[c] as f32 - s[c] as f32) * k;
            p[c] = v.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn img(c: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(4, 4, Rgba(c))
    }

    #[test]
    fn invert_twice_is_identity() {
        let a = img([10, 200, 77, 128]);
        assert_eq!(invert(&invert(&a)), a);
    }

    #[test]
    fn grayscale_equal_channels_keep_alpha() {
        let p = grayscale(&img([255, 0, 0, 99])).get_pixel(0, 0).0;
        assert!(p[0] == p[1] && p[1] == p[2] && p[3] == 99);
    }

    #[test]
    fn neutral_adjustments_do_nothing() {
        let a = img([10, 200, 77, 255]);
        assert_eq!(brightness_contrast(&a, 0.0, 0.0), a);
        let h = hue_saturation(&a, 0.0, 0.0, 0.0);
        for (x, y) in a.pixels().zip(h.pixels()) {
            for c in 0..4 {
                assert!((x[c] as i16 - y[c] as i16).abs() <= 1);
            }
        }
    }

    #[test]
    fn hue_shift_red_to_green() {
        let p = hue_saturation(&img([255, 0, 0, 255]), 120.0, 0.0, 0.0).get_pixel(0, 0).0;
        assert_eq!(p, [0, 255, 0, 255]);
    }

    #[test]
    fn blur_flat_image_unchanged_and_smooths_edges() {
        let a = img([50, 60, 70, 255]);
        assert_eq!(blur(&a, 3), a);
        let mut e = RgbaImage::from_pixel(9, 1, Rgba([0, 0, 0, 255]));
        e.put_pixel(4, 0, Rgba([255, 255, 255, 255]));
        let b = blur(&e, 1);
        assert!(b.get_pixel(4, 0)[0] < 255 && b.get_pixel(3, 0)[0] > 0);
    }

    #[test]
    fn posterize_two_levels() {
        let p = posterize(&img([100, 200, 0, 255]), 2).get_pixel(0, 0).0;
        assert_eq!(p, [0, 255, 0, 255]);
    }
}
