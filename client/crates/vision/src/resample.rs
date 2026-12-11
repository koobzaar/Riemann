//! Pillow's bicubic `Image.resize` for 8-bit RGB (libImaging/Resample.c), so the item-icon
//! test sees the same pixels the Python detector was tuned on.

const PRECISION_BITS: u32 = 32 - 8 - 2;
const SUPPORT: f64 = 2.0;

fn bicubic(x: f64) -> f64 {
    const A: f64 = -0.5;
    let x = x.abs();
    if x < 1.0 {
        ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0
    } else if x < 2.0 {
        (((x - 5.0) * x + 8.0) * x - 4.0) * A
    } else {
        0.0
    }
}

/// For each output pixel: the first input pixel and the fixed-point weights from there.
struct Coefficients {
    first: Vec<usize>,
    weights: Vec<Vec<i64>>,
}

fn coefficients(input: usize, output: usize) -> Coefficients {
    let scale = input as f64 / output as f64;
    let filter_scale = scale.max(1.0);
    let support = SUPPORT * filter_scale;
    let mut first = Vec::with_capacity(output);
    let mut weights = Vec::with_capacity(output);
    for out in 0..output {
        let center = (out as f64 + 0.5) * scale;
        // C's `(int)` truncates toward zero; the clamps below then bound the window.
        let min = ((center - support + 0.5).trunc().max(0.0)) as usize;
        let max = ((center + support + 0.5).trunc() as usize).min(input);
        let raw: Vec<f64> = (min..max).map(|x| bicubic((x as f64 - center + 0.5) / filter_scale)).collect();
        let total: f64 = raw.iter().sum();
        let fixed = raw
            .iter()
            .map(|w| {
                let normalized = if total == 0.0 { *w } else { w / total };
                let shifted = normalized * f64::from(1u32 << PRECISION_BITS);
                // Pillow rounds half away from zero before truncating.
                (if shifted < 0.0 { shifted - 0.5 } else { shifted + 0.5 }).trunc() as i64
            })
            .collect();
        first.push(min);
        weights.push(fixed);
    }
    Coefficients { first, weights }
}

fn clip8(sum: i64) -> u8 {
    u8::try_from((sum >> PRECISION_BITS).clamp(0, 255)).unwrap_or(u8::MAX)
}

/// Bicubic resize of packed RGB, horizontal pass first, each pass rounded to 8 bits as Pillow.
pub(crate) fn resize_rgb(src: &[u8], width: usize, height: usize, out_width: usize, out_height: usize) -> Vec<u8> {
    let horizontal = coefficients(width, out_width);
    let mut wide = vec![0u8; out_width * height * 3];
    for y in 0..height {
        for (x, (first, weights)) in horizontal.first.iter().zip(&horizontal.weights).enumerate() {
            for channel in 0..3 {
                let mut sum = 1i64 << (PRECISION_BITS - 1);
                for (k, weight) in weights.iter().enumerate() {
                    sum += i64::from(src[(y * width + first + k) * 3 + channel]) * weight;
                }
                wide[(y * out_width + x) * 3 + channel] = clip8(sum);
            }
        }
    }
    let vertical = coefficients(height, out_height);
    let mut out = vec![0u8; out_width * out_height * 3];
    for (y, (first, weights)) in vertical.first.iter().zip(&vertical.weights).enumerate() {
        for x in 0..out_width {
            for channel in 0..3 {
                let mut sum = 1i64 << (PRECISION_BITS - 1);
                for (k, weight) in weights.iter().enumerate() {
                    sum += i64::from(wide[((first + k) * out_width + x) * 3 + channel]) * weight;
                }
                out[(y * out_width + x) * 3 + channel] = clip8(sum);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_pillow_byte_for_byte() {
        // The item-icon crop at 1080p (126 × 81 -> 42 × 27). Expected bytes come from
        // `Image.frombytes(...).resize((42, 27))` in Pillow on the same pattern.
        let (w, h) = (126usize, 81usize);
        let pattern: Vec<u8> = (0..h)
            .flat_map(|y| (0..w).flat_map(move |x| [(x * 7 + y * 13) % 256, (x * x + y) % 256, (x * y) % 256]))
            .map(|v| u8::try_from(v).unwrap_or(u8::MAX))
            .collect();
        let expected = include_bytes!("../tests/fixtures/pillow_bicubic_126x81_to_42x27.rgb");
        assert_eq!(resize_rgb(&pattern, w, h, 42, 27), expected.as_slice());
    }
}
