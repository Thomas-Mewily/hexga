use super::*;

// This file contains a portion of the CSS Basic User Interface Module Level 3
// specification. In particular, the names for the cursor from the #cursor
// section and documentation for some of the variants were taken.
//
// The original document is https://www.w3.org/TR/css-ui-3/#cursor.
// Copyright © 2018 W3C® (MIT, ERCIM, Keio, Beihang)
//
// These documents were used under the terms of the following license. This W3C
// license as well as the W3C short notice apply to the `CursorIcon` enum's
// variants and documentation attached to them.

// --------- BEGINNING OF W3C LICENSE
// --------------------------------------------------------------
//
// License
//
// By obtaining and/or copying this work, you (the licensee) agree that you have
// read, understood, and will comply with the following terms and conditions.
//
// Permission to copy, modify, and distribute this work, with or without
// modification, for any purpose and without fee or royalty is hereby granted,
// provided that you include the following on ALL copies of the work or portions
// thereof, including modifications:
//
// - The full text of this NOTICE in a location viewable to users of the
//   redistributed or derivative work.
// - Any pre-existing intellectual property disclaimers, notices, or terms and
//   conditions. If none exist, the W3C Software and Document Short Notice
//   should be included.
// - Notice of any changes or modifications, through a copyright statement on
//   the new code or document such as "This software or document includes
//   material copied from or derived from [title and URI of the W3C document].
//   Copyright © [YEAR] W3C® (MIT, ERCIM, Keio, Beihang)."
//
// Disclaimers
//
// THIS WORK IS PROVIDED "AS IS," AND COPYRIGHT HOLDERS MAKE NO REPRESENTATIONS
// OR WARRANTIES, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO, WARRANTIES
// OF MERCHANTABILITY OR FITNESS FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF
// THE SOFTWARE OR DOCUMENT WILL NOT INFRINGE ANY THIRD PARTY PATENTS,
// COPYRIGHTS, TRADEMARKS OR OTHER RIGHTS.
//
// COPYRIGHT HOLDERS WILL NOT BE LIABLE FOR ANY DIRECT, INDIRECT, SPECIAL OR
// CONSEQUENTIAL DAMAGES ARISING OUT OF ANY USE OF THE SOFTWARE OR DOCUMENT.
//
// The name and trademarks of copyright holders may NOT be used in advertising
// or publicity pertaining to the work without specific, written prior
// permission. Title to copyright in this work will at all times remain with
// copyright holders.
//
// --------- END OF W3C LICENSE
// --------------------------------------------------------------------

// --------- BEGINNING OF W3C SHORT NOTICE
// ---------------------------------------------------------
//
// winit: https://github.com/rust-windowing/cursor-icon
//
// Copyright © 2023 World Wide Web Consortium, (Massachusetts Institute of
// Technology, European Research Consortium for Informatics and Mathematics,
// Keio University, Beihang). All Rights Reserved. This work is distributed
// under the W3C® Software License [1] in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE.
//
// [1] http://www.w3.org/Consortium/Legal/copyright-software
//
// --------- END OF W3C SHORT NOTICE
// --------------------------------------------------------------

#[derive(Debug)]
pub enum Cursor {
    Icon(CursorIcon), // Todo
                      //Custom(CustomCursor),
}
impl From<Cursor> for winit::window::Cursor {
    fn from(value: Cursor) -> Self {
        match value {
            Cursor::Icon(cursor_icon) => winit::window::Cursor::Icon(cursor_icon.into()),
        }
    }
}
impl From<CursorIcon> for Cursor {
    fn from(value: CursorIcon) -> Self {
        Self::Icon(value)
    }
}

/// Describes the appearance of the (usually mouse) cursor icon.
///
/// The names are taken from the CSS W3C specification:
/// <https://www.w3.org/TR/css-ui-3/#cursor>
///
/// # Examples
///
/// ```
/// use hexga_event_loop::window::CursorIcon;
///
/// // Get the cursor icon for the default cursor.
/// let cursor_icon = CursorIcon::Default;
/// ```
#[non_exhaustive]
#[bit_index(u64, default = one)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum CursorIcon {
    /// The platform-dependent default cursor. Often rendered as arrow.
    #[default]
    Default,

    /// A context menu is available for the object under the cursor. Often
    /// rendered as an arrow with a small menu-like graphic next to it.
    ContextMenu,

    /// Help is available for the object under the cursor. Often rendered as a
    /// question mark or a balloon.
    Help,

    /// The cursor is a pointer that indicates a link. Often rendered as the
    /// backside of a hand with the index finger extended.
    Pointer,

    /// A progress indicator. The program is performing some processing, but is
    /// different from [`CursorIcon::Wait`] in that the user may still interact
    /// with the program.
    Progress,

    /// Indicates that the program is busy and the user should wait. Often
    /// rendered as a watch or hourglass.
    Wait,

    /// Indicates that a cell or set of cells may be selected. Often rendered as
    /// a thick plus-sign with a dot in the middle.
    Cell,

    /// A simple crosshair (e.g., short line segments resembling a "+" sign).
    /// Often used to indicate a two dimensional bitmap selection mode.
    Crosshair,

    /// Indicates text that may be selected. Often rendered as an I-beam.
    Text,

    /// Indicates vertical-text that may be selected. Often rendered as a
    /// horizontal I-beam.
    VerticalText,

    /// Indicates an alias of/shortcut to something is to be created. Often
    /// rendered as an arrow with a small curved arrow next to it.
    Alias,

    /// Indicates something is to be copied. Often rendered as an arrow with a
    /// small plus sign next to it.
    Copy,

    /// Indicates something is to be moved.
    Move,

    /// Indicates that the dragged item cannot be dropped at the current cursor
    /// location. Often rendered as a hand or pointer with a small circle with a
    /// line through it.
    NoDrop,

    /// Indicates that the requested action will not be carried out. Often
    /// rendered as a circle with a line through it.
    NotAllowed,

    /// Indicates that something can be grabbed (dragged to be moved). Often
    /// rendered as the backside of an open hand.
    Grab,

    /// Indicates that something is being grabbed (dragged to be moved). Often
    /// rendered as the backside of a hand with fingers closed mostly out of
    /// view.
    Grabbing,

    /// The east border to be moved.
    EResize,

    /// The north border to be moved.
    NResize,

    /// The north-east corner to be moved.
    NeResize,

    /// The north-west corner to be moved.
    NwResize,

    /// The south border to be moved.
    SResize,

    /// The south-east corner to be moved.
    SeResize,

    /// The south-west corner to be moved.
    SwResize,

    /// The west border to be moved.
    WResize,

    /// The east and west borders to be moved.
    EwResize,

    /// The south and north borders to be moved.
    NsResize,

    /// The north-east and south-west corners to be moved.
    NeswResize,

    /// The north-west and south-east corners to be moved.
    NwseResize,

    /// Indicates that the item/column can be resized horizontally. Often
    /// rendered as arrows pointing left and right with a vertical bar
    /// separating them.
    ColResize,

    /// Indicates that the item/row can be resized vertically. Often rendered as
    /// arrows pointing up and down with a horizontal bar separating them.
    RowResize,

    /// Indicates that the something can be scrolled in any direction. Often
    /// rendered as arrows pointing up, down, left, and right with a dot in the
    /// middle.
    AllScroll,

    /// Indicates that something can be zoomed in. Often rendered as a
    /// magnifying glass with a "+" in the center of the glass.
    ZoomIn,

    /// Indicates that something can be zoomed in. Often rendered as a
    /// magnifying glass with a "-" in the center of the glass.
    ZoomOut,

    /// Indicates that the user will select the action that will be carried out.
    ///
    /// This is a non-standard extension of the w3c standard used in freedesktop
    /// cursor icon themes.
    DndAsk,

    /// Indicates that something can be moved or resized in any direction.
    ///
    /// This is a non-standard extension of the w3c standard used in freedesktop
    /// cursor icon themes.
    AllResize,

    // The `Pan*` ones are not in the W3C specification: the cursors Chromium shows while scrolling with the middle
    // button. No system has them: they are the bundled images (see `EventLoopParam::custom_cursor`).

    /// Scrolling to the east.
    PanEast,

    /// Scrolling to the north.
    PanNorth,

    /// Scrolling to the north-east.
    PanNorthEast,

    /// Scrolling to the north-west.
    PanNorthWest,

    /// Scrolling to the south.
    PanSouth,

    /// Scrolling to the south-east.
    PanSouthEast,

    /// Scrolling to the south-west.
    PanSouthWest,

    /// Scrolling to the west.
    PanWest,

    /// About to scroll in any direction: the middle button was just pressed.
    PanMiddle,

    /// About to scroll to the east or to the west only.
    PanMiddleHorizontal,

    /// About to scroll to the north or to the south only.
    PanMiddleVertical,
}
impl CursorIcon {
    /// The `Pan*` cursors of the 8 directions, clockwise from the east: one every 45 degrees.
    pub const PAN_DIRECTIONS: [Self; 8] = [
        Self::PanEast,
        Self::PanSouthEast,
        Self::PanSouth,
        Self::PanSouthWest,
        Self::PanWest,
        Self::PanNorthWest,
        Self::PanNorth,
        Self::PanNorthEast,
    ];

    /// The one of [`Self::PAN_DIRECTIONS`] the closest to this direction, or [`Self::PanMiddle`] when there is none (a
    /// zero vector, or `NaN`).
    ///
    /// In window coordinates, like the position of the mouse: x goes right, and y goes **down**.
    ///
    /// ```
    /// use hexga_event_loop::window::CursorIcon;
    /// use hexga_math::prelude::*;
    ///
    /// assert_eq!(CursorIcon::pan_towards(vec2(10., 0.)), CursorIcon::PanEast);
    /// assert_eq!(CursorIcon::pan_towards(vec2i(3, -3)), CursorIcon::PanNorthEast);
    /// assert_eq!(CursorIcon::pan_towards(vec2i(0, 0)), CursorIcon::PanMiddle);
    /// ```
    pub fn pan_towards<T>(direction: Vector2<T>) -> Self
    where
        T: CastInto<f64> + Copy,
    {
        // In `f64`, whatever the precision of the vector.
        let (x, y): (f64, f64) = (direction.x.cast_into(), direction.y.cast_into());
        if (x == 0. && y == 0.) || x.is_nan() || y.is_nan() {
            return Self::PanMiddle;
        }
        let eighths = (y.atan2(x) / std::f64::consts::FRAC_PI_4).round() as i32;
        Self::PAN_DIRECTIONS[eighths.rem_euclid(8) as usize]
    }

    /// The name of the cursor icon as defined in the w3c standard.
    /// Non-standard cursors such as "DndAsk" and "AllResize" are translated as
    /// "dnd-ask" and "all-resize" respectively.
    ///
    /// This name most of the time could be passed as is to cursor loading
    /// libraries on X11/Wayland and could be used as-is on web.

    /*
    /// # Examples
    ///
    /// ```ignore
    /// use cursor_icon::CursorIcon;
    /// use wayland_cursor::CursorTheme;
    ///
    /// # use wayland_client::Connection;
    /// # use wayland_client::protocol::wl_shm::WlShm;
    /// # fn test(conn: &Connection, shm: WlShm) -> Result<(), Box<dyn std::error::Error>> {
    /// // Choose a cursor to load.
    /// let cursor = CursorIcon::Help;
    ///
    /// // Load the Wayland cursor theme.
    /// let mut cursor_theme = CursorTheme::load(conn, shm, 32)?;
    ///
    /// // Load the cursor.
    /// let cursor = cursor_theme.get_cursor(cursor.name());
    /// if let Some(cursor) = cursor {
    ///     println!("Total number of images: {}", cursor.image_count());
    /// }
    /// # Ok(())
    /// # }
    /// ```
     */
    pub fn name(&self) -> &'static str {
        match self {
            CursorIcon::Default => "default",
            CursorIcon::ContextMenu => "context-menu",
            CursorIcon::Help => "help",
            CursorIcon::Pointer => "pointer",
            CursorIcon::Progress => "progress",
            CursorIcon::Wait => "wait",
            CursorIcon::Cell => "cell",
            CursorIcon::Crosshair => "crosshair",
            CursorIcon::Text => "text",
            CursorIcon::VerticalText => "vertical-text",
            CursorIcon::Alias => "alias",
            CursorIcon::Copy => "copy",
            CursorIcon::Move => "move",
            CursorIcon::NoDrop => "no-drop",
            CursorIcon::NotAllowed => "not-allowed",
            CursorIcon::Grab => "grab",
            CursorIcon::Grabbing => "grabbing",
            CursorIcon::EResize => "e-resize",
            CursorIcon::NResize => "n-resize",
            CursorIcon::NeResize => "ne-resize",
            CursorIcon::NwResize => "nw-resize",
            CursorIcon::SResize => "s-resize",
            CursorIcon::SeResize => "se-resize",
            CursorIcon::SwResize => "sw-resize",
            CursorIcon::WResize => "w-resize",
            CursorIcon::EwResize => "ew-resize",
            CursorIcon::NsResize => "ns-resize",
            CursorIcon::NeswResize => "nesw-resize",
            CursorIcon::NwseResize => "nwse-resize",
            CursorIcon::ColResize => "col-resize",
            CursorIcon::RowResize => "row-resize",
            CursorIcon::AllScroll => "all-scroll",
            CursorIcon::ZoomIn => "zoom-in",
            CursorIcon::ZoomOut => "zoom-out",
            CursorIcon::DndAsk => "dnd-ask",
            CursorIcon::AllResize => "all-resize",
            CursorIcon::PanEast => "pan-east",
            CursorIcon::PanNorth => "pan-north",
            CursorIcon::PanNorthEast => "pan-north-east",
            CursorIcon::PanNorthWest => "pan-north-west",
            CursorIcon::PanSouth => "pan-south",
            CursorIcon::PanSouthEast => "pan-south-east",
            CursorIcon::PanSouthWest => "pan-south-west",
            CursorIcon::PanWest => "pan-west",
            CursorIcon::PanMiddle => "pan-middle",
            CursorIcon::PanMiddleHorizontal => "pan-middle-horizontal",
            CursorIcon::PanMiddleVertical => "pan-middle-vertical",
        }
    }

    /// A list of alternative names for the cursor icon as commonly found in
    /// legacy Xcursor themes.
    ///
    /// This should only be used as a fallback in case the cursor theme does not
    /// adhere to the w3c standard.
    pub fn alt_names(&self) -> &[&'static str] {
        match self {
            CursorIcon::Default => &["left_ptr", "arrow", "top_left_arrow", "left_arrow"],
            CursorIcon::ContextMenu => &[],
            CursorIcon::Help => &["question_arrow", "whats_this"],
            CursorIcon::Pointer => &["hand2", "hand1", "hand", "pointing_hand"],
            CursorIcon::Progress => &["left_ptr_watch", "half-busy"],
            CursorIcon::Wait => &["watch"],
            CursorIcon::Cell => &["plus"],
            CursorIcon::Crosshair => &["cross"],
            CursorIcon::Text => &["xterm", "ibeam"],
            CursorIcon::VerticalText => &[],
            CursorIcon::Alias => &["link"],
            CursorIcon::Copy => &[],
            CursorIcon::Move => &[],
            CursorIcon::NoDrop => &["circle"],
            CursorIcon::NotAllowed => &["crossed_circle", "forbidden"],
            CursorIcon::Grab => &["openhand", "fleur"],
            CursorIcon::Grabbing => &["closedhand"],
            CursorIcon::EResize => &["right_side"],
            CursorIcon::NResize => &["top_side"],
            CursorIcon::NeResize => &["top_right_corner"],
            CursorIcon::NwResize => &["top_left_corner"],
            CursorIcon::SResize => &["bottom_side"],
            CursorIcon::SeResize => &["bottom_right_corner"],
            CursorIcon::SwResize => &["bottom_left_corner"],
            CursorIcon::WResize => &["left_side"],
            CursorIcon::EwResize => &["h_double_arrow", "size_hor"],
            CursorIcon::NsResize => &["v_double_arrow", "size_ver"],
            CursorIcon::NeswResize => &["fd_double_arrow", "size_bdiag"],
            CursorIcon::NwseResize => &["bd_double_arrow", "size_fdiag"],
            CursorIcon::ColResize => &["split_h", "h_double_arrow", "sb_h_double_arrow"],
            CursorIcon::RowResize => &["split_v", "v_double_arrow", "sb_v_double_arrow"],
            CursorIcon::AllScroll => &["size_all"],
            CursorIcon::ZoomIn => &[],
            CursorIcon::ZoomOut => &[],
            CursorIcon::DndAsk => &["copy"],
            CursorIcon::AllResize => &["move"],
            CursorIcon::PanEast => &[],
            CursorIcon::PanNorth => &[],
            CursorIcon::PanNorthEast => &[],
            CursorIcon::PanNorthWest => &[],
            CursorIcon::PanSouth => &[],
            CursorIcon::PanSouthEast => &[],
            CursorIcon::PanSouthWest => &[],
            CursorIcon::PanWest => &[],
            CursorIcon::PanMiddle => &[],
            CursorIcon::PanMiddleHorizontal => &[],
            CursorIcon::PanMiddleVertical => &[],
        }
    }
}

impl Display for CursorIcon {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.name())
    }
}

impl core::str::FromStr for CursorIcon {
    type Err = CursorError;

    /// Parse a string slice into [`CursorIcon`].
    ///
    /// The `name` is a lower kebab case [`CursorIcon`] variant name, e.g.
    /// `nesw-resize`. The set of possible valid `name` values matches exactly
    /// the set of [`CursorIcon::name`] outputs.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "default" => Ok(CursorIcon::Default),
            "context-menu" => Ok(CursorIcon::ContextMenu),
            "help" => Ok(CursorIcon::Help),
            "pointer" => Ok(CursorIcon::Pointer),
            "progress" => Ok(CursorIcon::Progress),
            "wait" => Ok(CursorIcon::Wait),
            "cell" => Ok(CursorIcon::Cell),
            "crosshair" => Ok(CursorIcon::Crosshair),
            "text" => Ok(CursorIcon::Text),
            "vertical-text" => Ok(CursorIcon::VerticalText),
            "alias" => Ok(CursorIcon::Alias),
            "copy" => Ok(CursorIcon::Copy),
            "move" => Ok(CursorIcon::Move),
            "no-drop" => Ok(CursorIcon::NoDrop),
            "not-allowed" => Ok(CursorIcon::NotAllowed),
            "grab" => Ok(CursorIcon::Grab),
            "grabbing" => Ok(CursorIcon::Grabbing),
            "e-resize" => Ok(CursorIcon::EResize),
            "n-resize" => Ok(CursorIcon::NResize),
            "ne-resize" => Ok(CursorIcon::NeResize),
            "nw-resize" => Ok(CursorIcon::NwResize),
            "s-resize" => Ok(CursorIcon::SResize),
            "se-resize" => Ok(CursorIcon::SeResize),
            "sw-resize" => Ok(CursorIcon::SwResize),
            "w-resize" => Ok(CursorIcon::WResize),
            "ew-resize" => Ok(CursorIcon::EwResize),
            "ns-resize" => Ok(CursorIcon::NsResize),
            "nesw-resize" => Ok(CursorIcon::NeswResize),
            "nwse-resize" => Ok(CursorIcon::NwseResize),
            "col-resize" => Ok(CursorIcon::ColResize),
            "row-resize" => Ok(CursorIcon::RowResize),
            "all-scroll" => Ok(CursorIcon::AllScroll),
            "zoom-in" => Ok(CursorIcon::ZoomIn),
            "zoom-out" => Ok(CursorIcon::ZoomOut),
            "dnd-ask" => Ok(CursorIcon::DndAsk),
            "all-resize" => Ok(CursorIcon::AllResize),
            "pan-east" => Ok(CursorIcon::PanEast),
            "pan-north" => Ok(CursorIcon::PanNorth),
            "pan-north-east" => Ok(CursorIcon::PanNorthEast),
            "pan-north-west" => Ok(CursorIcon::PanNorthWest),
            "pan-south" => Ok(CursorIcon::PanSouth),
            "pan-south-east" => Ok(CursorIcon::PanSouthEast),
            "pan-south-west" => Ok(CursorIcon::PanSouthWest),
            "pan-west" => Ok(CursorIcon::PanWest),
            "pan-middle" => Ok(CursorIcon::PanMiddle),
            "pan-middle-horizontal" => Ok(CursorIcon::PanMiddleHorizontal),
            "pan-middle-vertical" => Ok(CursorIcon::PanMiddleVertical),
            _ => Err(CursorError),
        }
    }
}

pub struct CursorError;
pub type CursorResult<T = ()> = Result<T, CursorError>;

/// The behavior of cursor grabbing.
///
/// Use this enum with [`Window::set_cursor_grab`] to grab the cursor.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum CursorGrab {
    /// No grabbing of the cursor is performed.
    #[default]
    None,
    /// The cursor is confined to the window area.
    ///
    /// There's no guarantee that the cursor will be hidden. You should hide it by yourself if you
    /// want to do so.
    ///
    ///  ## Platform-specific
    ///
    /// - **macOS:** Not implemented. Always returns an error for now.
    /// - **iOS / Android / Web:** Always returns an error.
    Confined,

    /// The cursor is locked inside the window area to the certain position.
    ///
    /// There's no guarantee that the cursor will be hidden. You should hide it by yourself if you
    /// want to do so.
    ///
    /// ## Platform-specific
    ///
    /// - **X11:** Not implemented. Always returns an error for now.
    /// - **iOS / Android:** Always returns an error.
    Locked,
}

impl From<CursorGrab> for winit::window::CursorGrabMode {
    fn from(value: CursorGrab) -> Self {
        match value {
            CursorGrab::None => winit::window::CursorGrabMode::None,
            CursorGrab::Confined => winit::window::CursorGrabMode::Confined,
            CursorGrab::Locked => winit::window::CursorGrabMode::Locked,
        }
    }
}

impl From<winit::window::CursorIcon> for CursorIcon {
    fn from(value: winit::window::CursorIcon) -> Self {
        match value {
            winit::window::CursorIcon::Default => CursorIcon::Default,
            winit::window::CursorIcon::ContextMenu => CursorIcon::ContextMenu,
            winit::window::CursorIcon::Help => CursorIcon::Help,
            winit::window::CursorIcon::Pointer => CursorIcon::Pointer,
            winit::window::CursorIcon::Progress => CursorIcon::Progress,
            winit::window::CursorIcon::Wait => CursorIcon::Wait,
            winit::window::CursorIcon::Cell => CursorIcon::Cell,
            winit::window::CursorIcon::Crosshair => CursorIcon::Crosshair,
            winit::window::CursorIcon::Text => CursorIcon::Text,
            winit::window::CursorIcon::VerticalText => CursorIcon::VerticalText,
            winit::window::CursorIcon::Alias => CursorIcon::Alias,
            winit::window::CursorIcon::Copy => CursorIcon::Copy,
            winit::window::CursorIcon::Move => CursorIcon::Move,
            winit::window::CursorIcon::NoDrop => CursorIcon::NoDrop,
            winit::window::CursorIcon::NotAllowed => CursorIcon::NotAllowed,
            winit::window::CursorIcon::Grab => CursorIcon::Grab,
            winit::window::CursorIcon::Grabbing => CursorIcon::Grabbing,
            winit::window::CursorIcon::EResize => CursorIcon::EResize,
            winit::window::CursorIcon::NResize => CursorIcon::NResize,
            winit::window::CursorIcon::NeResize => CursorIcon::NeResize,
            winit::window::CursorIcon::NwResize => CursorIcon::NwResize,
            winit::window::CursorIcon::SResize => CursorIcon::SResize,
            winit::window::CursorIcon::SeResize => CursorIcon::SeResize,
            winit::window::CursorIcon::SwResize => CursorIcon::SwResize,
            winit::window::CursorIcon::WResize => CursorIcon::WResize,
            winit::window::CursorIcon::EwResize => CursorIcon::EwResize,
            winit::window::CursorIcon::NsResize => CursorIcon::NsResize,
            winit::window::CursorIcon::NeswResize => CursorIcon::NeswResize,
            winit::window::CursorIcon::NwseResize => CursorIcon::NwseResize,
            winit::window::CursorIcon::ColResize => CursorIcon::ColResize,
            winit::window::CursorIcon::RowResize => CursorIcon::RowResize,
            winit::window::CursorIcon::AllScroll => CursorIcon::AllScroll,
            winit::window::CursorIcon::ZoomIn => CursorIcon::ZoomIn,
            winit::window::CursorIcon::ZoomOut => CursorIcon::ZoomOut,
            winit::window::CursorIcon::DndAsk => CursorIcon::DndAsk,
            winit::window::CursorIcon::AllResize => CursorIcon::AllResize,
            _ => CursorIcon::Default,
        }
    }
}

impl From<CursorIcon> for winit::window::CursorIcon {
    fn from(value: CursorIcon) -> Self {
        match value {
            CursorIcon::Default => winit::window::CursorIcon::Default,
            CursorIcon::ContextMenu => winit::window::CursorIcon::ContextMenu,
            CursorIcon::Help => winit::window::CursorIcon::Help,
            CursorIcon::Pointer => winit::window::CursorIcon::Pointer,
            CursorIcon::Progress => winit::window::CursorIcon::Progress,
            CursorIcon::Wait => winit::window::CursorIcon::Wait,
            CursorIcon::Cell => winit::window::CursorIcon::Cell,
            CursorIcon::Crosshair => winit::window::CursorIcon::Crosshair,
            CursorIcon::Text => winit::window::CursorIcon::Text,
            CursorIcon::VerticalText => winit::window::CursorIcon::VerticalText,
            CursorIcon::Alias => winit::window::CursorIcon::Alias,
            CursorIcon::Copy => winit::window::CursorIcon::Copy,
            CursorIcon::Move => winit::window::CursorIcon::Move,
            CursorIcon::NoDrop => winit::window::CursorIcon::NoDrop,
            CursorIcon::NotAllowed => winit::window::CursorIcon::NotAllowed,
            CursorIcon::Grab => winit::window::CursorIcon::Grab,
            CursorIcon::Grabbing => winit::window::CursorIcon::Grabbing,
            CursorIcon::EResize => winit::window::CursorIcon::EResize,
            CursorIcon::NResize => winit::window::CursorIcon::NResize,
            CursorIcon::NeResize => winit::window::CursorIcon::NeResize,
            CursorIcon::NwResize => winit::window::CursorIcon::NwResize,
            CursorIcon::SResize => winit::window::CursorIcon::SResize,
            CursorIcon::SeResize => winit::window::CursorIcon::SeResize,
            CursorIcon::SwResize => winit::window::CursorIcon::SwResize,
            CursorIcon::WResize => winit::window::CursorIcon::WResize,
            CursorIcon::EwResize => winit::window::CursorIcon::EwResize,
            CursorIcon::NsResize => winit::window::CursorIcon::NsResize,
            CursorIcon::NeswResize => winit::window::CursorIcon::NeswResize,
            CursorIcon::NwseResize => winit::window::CursorIcon::NwseResize,
            CursorIcon::ColResize => winit::window::CursorIcon::ColResize,
            CursorIcon::RowResize => winit::window::CursorIcon::RowResize,
            CursorIcon::AllScroll => winit::window::CursorIcon::AllScroll,
            CursorIcon::ZoomIn => winit::window::CursorIcon::ZoomIn,
            CursorIcon::ZoomOut => winit::window::CursorIcon::ZoomOut,
            CursorIcon::DndAsk => winit::window::CursorIcon::DndAsk,
            CursorIcon::AllResize => winit::window::CursorIcon::AllResize,
            CursorIcon::PanEast => winit::window::CursorIcon::EResize,
            CursorIcon::PanNorth => winit::window::CursorIcon::NResize,
            CursorIcon::PanNorthEast => winit::window::CursorIcon::NeResize,
            CursorIcon::PanNorthWest => winit::window::CursorIcon::NwResize,
            CursorIcon::PanSouth => winit::window::CursorIcon::SResize,
            CursorIcon::PanSouthEast => winit::window::CursorIcon::SeResize,
            CursorIcon::PanSouthWest => winit::window::CursorIcon::SwResize,
            CursorIcon::PanWest => winit::window::CursorIcon::WResize,
            CursorIcon::PanMiddle => winit::window::CursorIcon::AllScroll,
            CursorIcon::PanMiddleHorizontal => winit::window::CursorIcon::EwResize,
            CursorIcon::PanMiddleVertical => winit::window::CursorIcon::NsResize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_gives_the_closest_pan_cursor() {
        // Every degree, from the angle of the cursor: it covers 22 degrees on each side.
        for (i, icon) in CursorIcon::PAN_DIRECTIONS.into_iter().enumerate() {
            for offset in -22..=22 {
                let angle = ((i as i32 * 45 + offset) as f64).to_radians();
                let (x, y) = (angle.cos() * 100., angle.sin() * 100.);
                assert_eq!(CursorIcon::pan_towards(Vector2::new(x, y)), icon, "{x} {y}");
                assert_eq!(CursorIcon::pan_towards(Vector2::new(x as f32, y as f32)), icon, "{x} {y}");
                assert_eq!(CursorIcon::pan_towards(Vector2::new(x.round() as i64 * 1000, y.round() as i64 * 1000)), icon, "{x} {y}");
            }
        }
        // Tiny, huge, unsigned and infinite vectors.
        assert_eq!(CursorIcon::pan_towards(Vector2::new(0., 1e-300)), CursorIcon::PanSouth);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(-1e300, 0.)), CursorIcon::PanWest);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(5u8, 5u8)), CursorIcon::PanSouthEast);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(i8::MIN, 0)), CursorIcon::PanWest);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(f32::INFINITY, f32::NEG_INFINITY)), CursorIcon::PanNorthEast);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(f64::NAN, 1.)), CursorIcon::PanMiddle);
        assert_eq!(CursorIcon::pan_towards(Vector2::new(-0.0, 0.0)), CursorIcon::PanMiddle);
    }

    #[test]
    fn every_name_is_parsed_back() {
        for icon in CursorIcon::ALL {
            assert_eq!(icon.name().parse::<CursorIcon>().ok(), Some(icon), "{}", icon.name());
        }
    }
}
