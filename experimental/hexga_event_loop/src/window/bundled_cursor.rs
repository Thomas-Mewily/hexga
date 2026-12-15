//! The images of the cursors, bundled: the ones that the system doesn't have (`winit` would show an arrow, or a cursor that means something else): the
//! default images of every cursor, similar to the ones of the platforms. Currently the ones of Chromium, in
//! `assets/cursors` (BSD 3-Clause, see the license there).
use super::*;

macro_rules! bundled_cursor {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/cursors/", $name, ".cur"))
    };
}

/// The ones that Windows doesn't have (the other systems do). `ContextMenu` and `DndAsk` have no image: they stay an arrow.
const WINDOWS: [(CursorIcon, &[u8]); 10] = [
    (CursorIcon::VerticalText, bundled_cursor!("vertical_text")),
    (CursorIcon::Cell, bundled_cursor!("cell")),
    (CursorIcon::Alias, bundled_cursor!("aliasb")),
    (CursorIcon::Copy, bundled_cursor!("copy")),
    (CursorIcon::Grab, bundled_cursor!("hand_grab")),
    (CursorIcon::Grabbing, bundled_cursor!("hand_grabbing")),
    (CursorIcon::ColResize, bundled_cursor!("col_resize")),
    (CursorIcon::RowResize, bundled_cursor!("row_resize")),
    (CursorIcon::ZoomIn, bundled_cursor!("zoom_in")),
    (CursorIcon::ZoomOut, bundled_cursor!("zoom_out")),
];

/// The ones that no system has.
const PAN: [(CursorIcon, &[u8]); 11] = [
    (CursorIcon::PanEast, bundled_cursor!("pan_east")),
    (CursorIcon::PanNorth, bundled_cursor!("pan_north")),
    (CursorIcon::PanNorthEast, bundled_cursor!("pan_north_east")),
    (CursorIcon::PanNorthWest, bundled_cursor!("pan_north_west")),
    (CursorIcon::PanSouth, bundled_cursor!("pan_south")),
    (CursorIcon::PanSouthEast, bundled_cursor!("pan_south_east")),
    (CursorIcon::PanSouthWest, bundled_cursor!("pan_south_west")),
    (CursorIcon::PanWest, bundled_cursor!("pan_west")),
    (CursorIcon::PanMiddle, bundled_cursor!("pan_middle")),
    (CursorIcon::PanMiddleHorizontal, bundled_cursor!("pan_middle_horizontal")),
    (CursorIcon::PanMiddleVertical, bundled_cursor!("pan_middle_vertical")),
];

/// The file of the bundled cursor of this icon, if this system needs one.
pub(super) fn bundled_file(icon: CursorIcon) -> Option<&'static [u8]> {
    let windows: &[_] = if cfg!(windows) { &WINDOWS } else { &[] };
    windows.iter().chain(&PAN).find(|(bundled, _)| *bundled == icon).map(|&(_, file)| file)
}

/// The cursors that the systems draw themselves: the pointers of Chromium (of ChromeOS), as `.cur` files like the others.
/// Only to show them (see [`CursorImage::from_icon`]): the system cursors are never replaced by them.
const POINTERS: [(CursorIcon, &[u8]); 26] = [
    (CursorIcon::Default, bundled_cursor!("left_ptr")),
    (CursorIcon::ContextMenu, bundled_cursor!("context_menu")),
    (CursorIcon::DndAsk, bundled_cursor!("context_menu")),
    (CursorIcon::Help, bundled_cursor!("help")),
    (CursorIcon::Pointer, bundled_cursor!("hand2")),
    (CursorIcon::Progress, bundled_cursor!("throbber")),
    (CursorIcon::Wait, bundled_cursor!("throbber")),
    (CursorIcon::Crosshair, bundled_cursor!("crosshair")),
    (CursorIcon::Text, bundled_cursor!("xterm")),
    (CursorIcon::Move, bundled_cursor!("move")),
    (CursorIcon::AllScroll, bundled_cursor!("move")),
    (CursorIcon::AllResize, bundled_cursor!("move")),
    (CursorIcon::NoDrop, bundled_cursor!("nodrop")),
    (CursorIcon::NotAllowed, bundled_cursor!("nodrop")),
    (CursorIcon::EResize, bundled_cursor!("sb_horizontal_double_arrow")),
    (CursorIcon::WResize, bundled_cursor!("sb_horizontal_double_arrow")),
    (CursorIcon::EwResize, bundled_cursor!("sb_horizontal_double_arrow")),
    (CursorIcon::NResize, bundled_cursor!("sb_vertical_double_arrow")),
    (CursorIcon::SResize, bundled_cursor!("sb_vertical_double_arrow")),
    (CursorIcon::NsResize, bundled_cursor!("sb_vertical_double_arrow")),
    (CursorIcon::NeResize, bundled_cursor!("top_right_corner")),
    (CursorIcon::SwResize, bundled_cursor!("top_right_corner")),
    (CursorIcon::NeswResize, bundled_cursor!("top_right_corner")),
    (CursorIcon::NwResize, bundled_cursor!("top_left_corner")),
    (CursorIcon::SeResize, bundled_cursor!("top_left_corner")),
    (CursorIcon::NwseResize, bundled_cursor!("top_left_corner")),
];

impl CursorImage {
    /// A default image of this cursor, bundled with the engine, on every platform: for every cursor. Same as
    /// [`CursorIcon::to_image`].
    ///
    /// It looks like what the platforms draw (an arrow, a hand...), not exactly like it: the system cursors stay the ones
    /// of the system. It also gives the images that replace the missing cursors of a system (see
    /// [`EventLoopParam::custom_cursor`]). `Progress` and `Wait` are still (no animation).
    ///
    /// The images can change: currently they are the ones of Chromium (see `assets/cursors`).
    ///
    /// ```
    /// use hexga_event_loop::window::{CursorIcon, CursorImage};
    ///
    /// assert!(CursorImage::from_icon(CursorIcon::PanEast).is_some());
    /// assert!(CursorIcon::ALL.into_iter().all(|icon| CursorImage::from_icon(icon).is_some()));
    /// ```
    pub fn from_icon(icon: CursorIcon) -> Option<Self> {
        let (_, file) = WINDOWS.iter().chain(&PAN).chain(&POINTERS).find(|(bundled, _)| *bundled == icon)?;
        Some(<Self as hexga_encoding::prelude::LoadExtension>::load_from_bytes(file).expect("the bundled cursors are valid"))
    }
}

impl CursorIcon {
    /// A default image of this cursor, similar to the one of the platform (see [`CursorImage::from_icon`]).
    ///
    /// ```
    /// use hexga_event_loop::window::CursorIcon;
    ///
    /// let arrow = CursorIcon::Default.to_image().unwrap();
    /// assert!(arrow.center.x > 0);
    /// ```
    pub fn to_image(self) -> Option<CursorImage> { CursorImage::from_icon(self) }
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
    fn every_cursor_has_an_image() {
        for icon in CursorIcon::ALL {
            let cursor = CursorImage::from_icon(icon).unwrap_or_else(|| panic!("{icon}: no image"));
            let (width, height) = (cursor.image.width(), cursor.image.height());
            assert!(width == height && width >= 16, "{icon}: {width}x{height}");
            assert!((0..width).contains(&cursor.center.x) && (0..height).contains(&cursor.center.y), "{icon}");
            assert!(cursor.image.pixels().iter().any(|pixel| pixel.a == 255), "{icon}: empty");
        }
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

