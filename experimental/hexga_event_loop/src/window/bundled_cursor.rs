//! The cursors that the system doesn't have (`winit` would show an arrow, or a cursor that means something else): the
//! ones of Chromium, in `assets/cursors` (BSD 3-Clause, see the license there).
use super::*;

macro_rules! chromium_cursor {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/cursors/", $name, ".cur"))
    };
}

/// The ones that Windows doesn't have (the other systems do). `ContextMenu` and `DndAsk` have no image: they stay an arrow.
const WINDOWS: [(CursorIcon, &[u8]); 10] = [
    (CursorIcon::VerticalText, chromium_cursor!("vertical_text")),
    (CursorIcon::Cell, chromium_cursor!("cell")),
    (CursorIcon::Alias, chromium_cursor!("aliasb")),
    (CursorIcon::Copy, chromium_cursor!("copy")),
    (CursorIcon::Grab, chromium_cursor!("hand_grab")),
    (CursorIcon::Grabbing, chromium_cursor!("hand_grabbing")),
    (CursorIcon::ColResize, chromium_cursor!("col_resize")),
    (CursorIcon::RowResize, chromium_cursor!("row_resize")),
    (CursorIcon::ZoomIn, chromium_cursor!("zoom_in")),
    (CursorIcon::ZoomOut, chromium_cursor!("zoom_out")),
];

/// The ones that no system has.
const PAN: [(CursorIcon, &[u8]); 11] = [
    (CursorIcon::PanEast, chromium_cursor!("pan_east")),
    (CursorIcon::PanNorth, chromium_cursor!("pan_north")),
    (CursorIcon::PanNorthEast, chromium_cursor!("pan_north_east")),
    (CursorIcon::PanNorthWest, chromium_cursor!("pan_north_west")),
    (CursorIcon::PanSouth, chromium_cursor!("pan_south")),
    (CursorIcon::PanSouthEast, chromium_cursor!("pan_south_east")),
    (CursorIcon::PanSouthWest, chromium_cursor!("pan_south_west")),
    (CursorIcon::PanWest, chromium_cursor!("pan_west")),
    (CursorIcon::PanMiddle, chromium_cursor!("pan_middle")),
    (CursorIcon::PanMiddleHorizontal, chromium_cursor!("pan_middle_horizontal")),
    (CursorIcon::PanMiddleVertical, chromium_cursor!("pan_middle_vertical")),
];

/// The file of the bundled cursor of this icon, if this system needs one.
pub(super) fn bundled_file(icon: CursorIcon) -> Option<&'static [u8]> {
    let windows: &[_] = if cfg!(windows) { &WINDOWS } else { &[] };
    windows.iter().chain(&PAN).find(|(bundled, _)| *bundled == icon).map(|&(_, file)| file)
}

impl CursorImage {
    /// The image of Chromium of this cursor, bundled with the engine, on every platform. `None` for the cursors that
    /// every system draws itself (ex: `Default`, `Pointer`, `Text`): their image is the one of the system.
    ///
    /// ```
    /// use hexga_event_loop::window::{CursorIcon, CursorImage};
    ///
    /// assert!(CursorImage::chromium(CursorIcon::PanEast).is_some());
    /// assert!(CursorImage::chromium(CursorIcon::Default).is_none());
    /// ```
    pub fn chromium(icon: CursorIcon) -> Option<Self> {
        let (_, file) = WINDOWS.iter().chain(&PAN).find(|(bundled, _)| *bundled == icon)?;
        Some(<Self as hexga_encoding::prelude::LoadExtension>::load_from_bytes(file).expect("the bundled cursors are valid"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_encoding::prelude::*;
    use hexga_image::image::ImageExt;

    #[test]
    fn the_bundled_cursors_are_the_missing_ones() {
        let windows = if cfg!(windows) { WINDOWS.len() } else { 0 };
        assert_eq!(CursorIcon::ALL.into_iter().filter(|icon| bundled_file(*icon).is_some()).count(), windows + PAN.len());
        assert!(bundled_file(CursorIcon::Default).is_none());
    }

    #[test]
    fn every_bundled_cursor_is_visible() {
        for (icon, file) in WINDOWS.into_iter().chain(PAN) {
            let image = CursorImage::load_from_bytes(file).unwrap_or_else(|e| panic!("{icon}: {e}"));
            // 32 pixels, and maybe the margin of the outline.
            let (width, height) = (image.image.width(), image.image.height());
            assert!(width == height && (width == 32 || width == 34), "{icon}");
            assert!((0..width).contains(&image.center.x) && (0..height).contains(&image.center.y), "{icon}");
            // A shape on a transparent background.
            assert!(image.image.pixels().iter().filter(|pixel| pixel.a == 255).count() > 40, "{icon}");
            assert!(image.image.pixels().iter().any(|pixel| pixel.a == 0), "{icon}");
            assert!(image.source(1.).is_some() && image.source(1.5).is_some(), "{icon}");
        }
        assert_eq!(CursorImage::load_from_bytes(WINDOWS[4].1).unwrap().center, vec2i(13, 13));
        assert_eq!(CursorImage::load_from_bytes(PAN[0].1).unwrap().center, vec2i(16, 16));
        assert!(CursorImage::load_from_bytes(b"not a cursor").is_err());
        assert!(CursorImage::load_from_bytes(b"").is_err());
    }

    #[test]
    fn saved_cursors_are_loaded_back() {
        for (icon, file) in WINDOWS.into_iter().chain(PAN) {
            let cursor = CursorImage::load_from_bytes(file).unwrap();
            let (bytes, _) = cursor.save_to_bytes().unwrap();
            assert_eq!(CursorImage::load_from_bytes(&bytes).unwrap(), cursor, "{icon}");

            #[cfg(feature = "serde")]
            {
                let (bytes, _) = cursor.save_to_bytes_with_extension(Some("ron")).unwrap();
                assert_eq!(CursorImage::load_from_bytes_with_extension(&bytes, Some("ron")).unwrap(), cursor, "{icon}");
            }
        }
    }
}
