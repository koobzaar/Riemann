//! The crop of a card's text, as large as a client of a measured size shows it.

use std::ops::RangeInclusive;

use crate::{
    card::Title,
    frame::{Area, Frame},
    panel::TITLE_TEXT,
    resample::resize_rgb,
};

/// Client pixels in a reference pixel at 1080p and at 1440p, where the reading of a card's text
/// was measured.
const MEASURED_SCALES: RangeInclusive<f64> = 3.0..=4.0;
/// A smaller client draws thinner strokes, which never get as bright: this many gray levels less
/// for each client pixel fewer in a reference one keep a title as heavy as at 1080p. From the
/// recorded frames resized, as no smaller client was recorded.
const DIMMER_BY_SCALE: f64 = 20.0;

/// The text in `area`. A client smaller or larger than the measured ones has it resized to the
/// nearest of them: the title's signature and the OCR then see what they were measured on,
/// whatever the size of the window.
pub(crate) fn text_crop(frame: &Frame<'_>, area: Area) -> Option<Title> {
    let rgb = frame.copy_rgb(area);
    let scale = frame.placement().scale();
    if MEASURED_SCALES.contains(&scale) {
        return Title::new(area.width, area.height, rgb).ok();
    }
    let resized = |pixels: usize| ((pixels as f64 * measured(scale) / scale).round() as usize).max(1);
    let (width, height) = (resized(area.width), resized(area.height));
    Title::new(width, height, resize_rgb(&rgb, area.width, area.height, width, height)).ok()
}

/// The crop a reader is given: the text of a smaller client made as bright as a measured one
/// draws it. Not the crop of a title's signature, where it would make text of the reveal's light.
pub(crate) fn for_reading(crop: Title, frame: &Frame<'_>) -> Option<Title> {
    let scale = frame.placement().scale();
    let text = f64::from(TITLE_TEXT);
    // Brighter text under the same threshold is the same text under a lower one.
    let gain = text / (text - DIMMER_BY_SCALE * (measured(scale) - scale).max(0.0));
    if gain <= 1.0 {
        return Some(crop);
    }
    // At most 255 after the `min`.
    let brighter = crop.rgb().iter().map(|value| (f64::from(*value) * gain).round().min(255.0) as u8).collect();
    Title::new(crop.width(), crop.height(), brighter).ok()
}

/// The measured scale nearest to a client's.
fn measured(scale: f64) -> f64 {
    scale.clamp(*MEASURED_SCALES.start(), *MEASURED_SCALES.end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        frame::Layout,
        geometry::{Rect, Size},
    };

    /// The crop of the reference rows 70 to 91 of a client all of one gray, and what a reader gets.
    fn crops(client: Size, gray: u8) -> (Title, Title) {
        let (width, height) = (client.width as usize, client.height as usize);
        let pixels = vec![gray; width * height * 3];
        let frame = Frame::new(&pixels, width, height, Layout::Rgb, client, (0, 0)).expect("sized");
        let area = frame.area(Rect::new(200, 70, 300, 91)).expect("inside");
        let crop = text_crop(&frame, area).expect("a crop");
        (crop.clone(), for_reading(crop, &frame).expect("a crop"))
    }

    #[test]
    fn a_client_of_a_measured_size_keeps_its_own_pixels() {
        for (client, rows) in [(Size::new(1920, 1080), 63), (Size::new(2560, 1440), 84), (Size::new(1920, 1200), 70)] {
            let (crop, read) = crops(client, 150);
            assert_eq!(crop.height(), rows, "{client:?}");
            assert!(crop.rgb().iter().all(|value| *value == 150), "{client:?}");
            assert_eq!(read, crop, "{client:?}");
        }
    }

    #[test]
    fn a_smaller_client_is_read_as_large_and_as_bright_as_at_1080p_and_a_larger_one_as_at_1440p() {
        let (small, read) = crops(Size::new(1280, 720), 145);
        assert_eq!((small.width(), small.height()), (300, 63));
        assert!(small.rgb().iter().all(|value| *value == 145), "the signature keeps what the client shows");
        assert!(read.rgb().iter().all(|value| *value == 165), "what 720p draws at 145 is text to a reader");
        let (large, read) = crops(Size::new(3840, 2160), 150);
        assert_eq!((large.width(), large.height()), (400, 84));
        assert!(large.rgb().iter().all(|value| *value == 150));
        assert_eq!(read, large, "a larger client is as bright");
    }
}
