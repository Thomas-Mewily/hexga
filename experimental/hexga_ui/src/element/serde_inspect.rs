//! Any value that serde serializes, inspected and edited: its fields in a tree, each one with its editor
//! ([`UiSerdeInspector`]), or the RON or the JSON of the part clicked in its tree, edited as a text ([`UiSerdeEditor`]).
//!
//! Both edit a part, not the whole value: the value is serialized, the part edited is replaced by its new text, and the whole
//! value is deserialized from it. The edit is applied only when it deserializes: it can fail (a text that isn't RON, a field
//! that refuses this value...), and the value stays as it was.
use super::*;
use hexga_encoding::EncodeError;
use hexga_encoding::traits::{FromJson, FromRon, ToJson, ToRon};
use serde::de::DeserializeOwned;
use serde::ser::{self, Serialize, Serializer};
use std::fmt::{self, Display, Formatter};

/// The fields of any value that serde serializes, in a tree named [`Self::name`]: each field has its editor, a checkbox for a
/// `bool`, a number input for a number, a text input for a text, a char or the name of a variant without data. The structs, the
/// lists, the maps and the variants with data are headers to open.
///
/// No need to implement anything: `#[derive(Serialize, Deserialize)]` is enough (unlike [`UiInspect`]). An edit is applied when
/// the value deserializes with it: else the value stays as it was, and the error is shown in a toast.
///
/// ```ignore
/// #[derive(Serialize, Deserialize)]
/// struct Player { name: String, life: i32, weapon: Option<Weapon> }
///
/// if ui.ui_serde(&mut player, "Player") {
///     println!("{} has {} lives", player.name, player.life);
/// }
/// UiSerdeInspector::new("Settings").with_open(false).show(ui, &mut settings);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiSerdeInspector<'a> {
    /// The header of its tree.
    pub name: &'a str,
    /// Its tree is open the first time it is shown: then it stays as it is clicked.
    pub open: bool,
}
impl<'a> UiSerdeInspector<'a> {
    /// Open the first time.
    pub const fn new(name: &'a str) -> Self {
        Self { name, open: true }
    }
    pub const fn with_open(self, open: bool) -> Self {
        Self { open, ..self }
    }

    /// Draws the tree of `value`, and applies what was edited in it when the value deserializes with it. Gives `true` when it
    /// changed.
    pub fn show<D: UiDrawer, T: Serialize + DeserializeOwned>(&self, ui: &mut D, value: &mut T) -> bool {
        let mut root = match Node::of(value) {
            Ok(root) => root,
            Err(error) => {
                let mut row = ui.ui_property(self.name);
                row.ui_add(UiText::caption(error));
                return false;
            }
        };
        let mut path = Vec::new();
        let mut edit = None;
        inspect(ui, Label::Name(self.name), &root, &mut path, self.open, &mut edit);
        let Some((path, text)) = edit else { return false };
        match root.splice::<T>(&path, &text, UiSerdeFormat::Ron) {
            Ok(edited) => {
                *value = edited;
                error_toast(ui, self.name, None);
                true
            }
            Err(error) => {
                error_toast(ui, self.name, Some(&error));
                false
            }
        }
    }
}

/// The text a [`UiSerdeEditor`] shows a value in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiSerdeFormat {
    #[default]
    Ron,
    Json,
}
impl UiSerdeFormat {
    pub const ALL: [Self; 2] = [Self::Ron, Self::Json];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ron => "RON",
            Self::Json => "JSON",
        }
    }

    /// `value` as a text in this format, on several lines.
    fn encode<T: Serialize>(self, value: &T) -> Result<String, String> {
        match self {
            Self::Ron => value.to_ron(),
            Self::Json => value.to_json(),
        }
        .map_err(reason)
    }
    fn decode<T: DeserializeOwned>(self, text: &str) -> Result<T, String> {
        match self {
            Self::Ron => T::from_ron(text),
            Self::Json => T::from_json(text),
        }
        .map_err(reason)
    }
}

/// Why a text didn't deserialize, as its format says it, without where: it is in the text of the whole value, not in the text
/// edited.
fn reason(error: EncodeError) -> String {
    let reason = match error {
        EncodeError::Markup(markup) => markup.reason,
        error => error.to_string(),
    };
    // RON: `3:11-3:16: Unexpected...`. JSON: `... at line 1 column 5`.
    let start = match reason.split_once(": ") {
        Some((at, _)) if !at.is_empty() && at.chars().all(|c| c.is_ascii_digit() || c == ':' || c == '-') => at.len() + 2,
        _ => 0,
    };
    let end = reason.rfind(" at line ").filter(|&end| end >= start).unwrap_or(reason.len());
    reason[start..end].to_owned()
}

/// `text` cut in lines at its spaces, so that each line fits in `width` when drawn at `size` (in the current world).
fn wrapped<D: UiDrawer>(ui: &D, text: &str, size: float, width: float) -> String {
    let mut wrapped = String::with_capacity(text.len());
    // Where its last line starts.
    let mut line = 0;
    for word in text.split(' ') {
        if wrapped.len() == line {
            wrapped.push_str(word);
            continue;
        }
        let space = wrapped.len();
        wrapped.push(' ');
        wrapped.push_str(word);
        if ui.text_size(&wrapped[line..], size).x > width {
            wrapped.replace_range(space..space + 1, "\n");
            line = space + 1;
        }
    }
    wrapped
}

/// Any value that serde serializes, as a tree: click a part of it (a field, an item of a list, a value of a map, or the whole
/// value) to see its RON or its JSON, and edit it. Each edit that deserializes changes the value: one part at a time, the rest
/// staying as it is. While the text doesn't deserialize, it is kept with its error, and the value stays as it was.
///
/// Keep it from one frame to the next: it holds the part selected and its text.
///
/// ```ignore
/// let mut editor = UiSerdeEditor::new();
/// // At each frame:
/// if editor.show(ui, &mut level) {
///     level.rebuild();
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct UiSerdeEditor {
    pub format: UiSerdeFormat,
    /// The number of lines of the tree shown (its height): it scrolls.
    pub tree_lines: usize,
    /// The number of lines of the text shown (its height).
    pub lines: usize,
    /// The part selected: the index of a child, at each level. Empty: the whole value.
    selected: Vec<usize>,
    /// The text of the part selected.
    text: String,
    /// Why the text doesn't deserialize.
    error: Option<String>,
    /// The text was focused in the previous frame: it isn't written again from the value, so the cursor stays.
    editing: bool,
}
impl Default for UiSerdeEditor {
    fn default() -> Self {
        Self::new()
    }
}
impl UiSerdeEditor {
    /// In RON, the whole value selected.
    pub const fn new() -> Self {
        Self { format: UiSerdeFormat::Ron, tree_lines: 8, lines: 8, selected: Vec::new(), text: String::new(), error: None, editing: false }
    }
    pub fn with_format(self, format: UiSerdeFormat) -> Self {
        Self { format, ..self }
    }
    pub fn with_tree_lines(self, tree_lines: usize) -> Self {
        Self { tree_lines, ..self }
    }
    pub fn with_lines(self, lines: usize) -> Self {
        Self { lines, ..self }
    }

    /// Why the text of the part selected doesn't deserialize: the value doesn't change while it is shown.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Draws the format to choose, the tree of `value`, then the text of the part selected. Gives `true` when an edit of the text
    /// changed the value.
    pub fn show<D: UiDrawer, T: Serialize + DeserializeOwned>(&mut self, ui: &mut D, value: &mut T) -> bool {
        let mut root = match Node::of(value) {
            Ok(root) => root,
            Err(error) => {
                ui.ui_add(UiText::caption(error));
                return false;
            }
        };
        let mut format = self.format;
        ui.ui_radios(&mut format, &UiSerdeFormat::ALL.map(|format| (format, format.name())), UiToggleLook::Button);
        if format != self.format {
            self.format = format;
            self.reset();
        }
        if root.at(&self.selected).is_none() {
            self.selected.clear();
            self.reset();
        }

        // The tree: a click selects a part.
        let style = ui.ui_style();
        let mut clicked = None;
        {
            let mut tree = ui.ui_scroll_area(UiVec::new(UiFloat::ZERO, style.list.item * self.tree_lines as float));
            let mut path = Vec::new();
            tree_node(&mut *tree, None, &root, &mut path, &self.selected, &mut clicked);
        }
        if let Some(clicked) = clicked
            && clicked != self.selected
        {
            self.selected = clicked;
            self.reset();
        }

        // The text of the part selected: written again from the value while it isn't edited.
        let part = root.at(&self.selected).unwrap_or(&root);
        if !self.editing && self.error.is_none() {
            match self.format.encode(part) {
                Ok(text) if text != self.text => self.text = text,
                Ok(_) => {}
                Err(error) => self.error = Some(error),
            }
        }
        let edited = UiTextInput::code(self.lines).show(ui, &mut self.text).value;
        self.editing = edited.focused;
        let mut changed = false;
        if edited.changed {
            match root.splice::<T>(&self.selected, &self.text, self.format) {
                Ok(edited) => {
                    *value = edited;
                    self.error = None;
                    changed = true;
                }
                Err(error) => {
                    let (size, width) = (ui.ui_world(&style.text.caption), ui.ui_remaining().size.x);
                    self.error = Some(wrapped(&*ui, &error, size, width));
                }
            }
        }

        match &self.error {
            Some(error) => {
                let mut red = ui.ui_scope_style_mut(|style| {
                    style.color.text = ERROR;
                    style.color.text_dim = ERROR;
                });
                red.ui_add(UiText::caption(error.as_str()));
            }
            None => {
                ui.ui_add(UiText::caption(ui_format!("{}: each valid edit changes it", PathShown(&root, &self.selected))));
            }
        }
        changed
    }

    /// The text is written again from the value at the next frame.
    fn reset(&mut self) {
        self.editing = false;
        self.error = None;
    }
}

/// The color of an error.
const ERROR: Color = Color::rgba(1., 0.25, 0.2, 1.);

/// A value, as serde sees it: what it was serialized into. Kept to edit a part of it, then serialized again (see
/// [`Node::splice`]).
#[derive(Clone, Debug, PartialEq)]
enum Node {
    Unit,
    Bool(bool),
    /// The value, and its number of bits.
    Signed(i128, u8),
    /// The value, and its number of bits.
    Unsigned(u128, u8),
    /// The value, and if it is a `f32`.
    Float(f64, bool),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    None,
    Some(Box<Node>),
    UnitStruct(&'static str),
    NewtypeStruct(&'static str, Box<Node>),
    TupleStruct(&'static str, Vec<Node>),
    Struct(&'static str, Vec<(&'static str, Node)>),
    UnitVariant(Variant),
    NewtypeVariant(Variant, Box<Node>),
    TupleVariant(Variant, Vec<Node>),
    StructVariant(Variant, Vec<(&'static str, Node)>),
    Seq(Vec<Node>),
    Tuple(Vec<Node>),
    Map(Vec<(Node, Node)>),
    /// Where the part edited is: serialized as [`SPLICE`], then replaced by its text.
    Splice,
}

/// A variant of an enum, as serde names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Variant {
    /// The name of the enum.
    name: &'static str,
    index: u32,
    variant: &'static str,
}

/// Serialized in the place of the part edited, then replaced by its text.
const SPLICE: &str = "hexga_ui_serde_splice_5f1c9a3e";

/// The biggest integer a [`float`] holds exactly: a bigger one is edited as a text.
const EXACT: i128 = 1 << float::MANTISSA_DIGITS;

impl Node {
    fn of<T: Serialize>(value: &T) -> Result<Self, String> {
        value.serialize(NodeSerializer).map_err(|error| error.0)
    }

    /// What it wraps, shown in its place: an `Option`, a newtype, a variant with one value.
    fn wrapped(&self) -> Option<&Node> {
        match self {
            Node::Some(node) | Node::NewtypeStruct(_, node) | Node::NewtypeVariant(_, node) => Some(node),
            _ => None,
        }
    }

    /// It has parts shown under it: a struct, a tuple, a list, a map, a variant with several values.
    fn is_composite(&self) -> bool {
        matches!(
            self,
            Node::TupleStruct(..) | Node::Struct(..) | Node::TupleVariant(..) | Node::StructVariant(..) | Node::Seq(_) | Node::Tuple(_) | Node::Map(_)
        )
    }

    /// The number of its children.
    fn len(&self) -> usize {
        match self {
            Node::Some(_) | Node::NewtypeStruct(..) | Node::NewtypeVariant(..) => 1,
            Node::TupleStruct(_, items) | Node::TupleVariant(_, items) | Node::Seq(items) | Node::Tuple(items) => items.len(),
            Node::Struct(_, fields) | Node::StructVariant(_, fields) => fields.len(),
            Node::Map(entries) => entries.len(),
            _ => 0,
        }
    }

    /// Its child `index`, with its name. The children of a map are its values (named by their key).
    fn child(&self, index: usize) -> Option<(Label<'_>, &Node)> {
        match self {
            Node::Some(node) | Node::NewtypeStruct(_, node) | Node::NewtypeVariant(_, node) => (index == 0).then_some((Label::Wrapped, &**node)),
            Node::TupleStruct(_, items) | Node::TupleVariant(_, items) | Node::Seq(items) | Node::Tuple(items) => items.get(index).map(|item| (Label::Index(index), item)),
            Node::Struct(_, fields) | Node::StructVariant(_, fields) => fields.get(index).map(|(name, field)| (Label::Field(*name), field)),
            Node::Map(entries) => entries.get(index).map(|(key, value)| (Label::Key(key), value)),
            _ => None,
        }
    }
    fn child_mut(&mut self, index: usize) -> Option<&mut Node> {
        match self {
            Node::Some(node) | Node::NewtypeStruct(_, node) | Node::NewtypeVariant(_, node) => (index == 0).then_some(&mut **node),
            Node::TupleStruct(_, items) | Node::TupleVariant(_, items) | Node::Seq(items) | Node::Tuple(items) => items.get_mut(index),
            Node::Struct(_, fields) | Node::StructVariant(_, fields) => fields.get_mut(index).map(|(_, field)| field),
            Node::Map(entries) => entries.get_mut(index).map(|(_, value)| value),
            _ => None,
        }
    }

    /// The part at `path`: the index of a child, at each level.
    fn at(&self, path: &[usize]) -> Option<&Node> {
        path.iter().try_fold(self, |node, &index| node.child(index).map(|(_, child)| child))
    }
    fn at_mut(&mut self, path: &[usize]) -> Option<&mut Node> {
        let mut node = self;
        for &index in path {
            node = node.child_mut(index)?;
        }
        Some(node)
    }

    /// The value deserialized from this one in `format`, where the part at `path` is replaced by `text` (in `format`): the rest
    /// stays as it is. This one doesn't change.
    fn splice<T: DeserializeOwned>(&mut self, path: &[usize], text: &str, format: UiSerdeFormat) -> Result<T, String> {
        let part = self.at_mut(path).ok_or_else(|| "this part is gone".to_owned())?;
        let kept = std::mem::replace(part, Node::Splice);
        let whole = format.encode(&*self);
        if let Some(part) = self.at_mut(path) {
            *part = kept;
        }
        let whole = whole?;
        // Only letters, digits and `_`: written the same in RON and in JSON.
        let marker = format!("\"{SPLICE}\"");
        if whole.matches(marker.as_str()).count() != 1 {
            return Err("the part edited wasn't found in the value".to_owned());
        }
        format.decode(&whole.replacen(marker.as_str(), text, 1))
    }
}

/// Written back as it was serialized: with the same names, the same kinds of integers and of floats...
impl Serialize for Node {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use ser::{SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct, SerializeTupleVariant};
        match self {
            Node::Unit => serializer.serialize_unit(),
            Node::Bool(value) => serializer.serialize_bool(*value),
            Node::Signed(value, 8) => serializer.serialize_i8(*value as i8),
            Node::Signed(value, 16) => serializer.serialize_i16(*value as i16),
            Node::Signed(value, 32) => serializer.serialize_i32(*value as i32),
            Node::Signed(value, 64) => serializer.serialize_i64(*value as i64),
            Node::Signed(value, _) => serializer.serialize_i128(*value),
            Node::Unsigned(value, 8) => serializer.serialize_u8(*value as u8),
            Node::Unsigned(value, 16) => serializer.serialize_u16(*value as u16),
            Node::Unsigned(value, 32) => serializer.serialize_u32(*value as u32),
            Node::Unsigned(value, 64) => serializer.serialize_u64(*value as u64),
            Node::Unsigned(value, _) => serializer.serialize_u128(*value),
            Node::Float(value, true) => serializer.serialize_f32(*value as f32),
            Node::Float(value, false) => serializer.serialize_f64(*value),
            Node::Char(value) => serializer.serialize_char(*value),
            Node::Str(value) => serializer.serialize_str(value),
            Node::Bytes(value) => serializer.serialize_bytes(value),
            Node::None => serializer.serialize_none(),
            Node::Some(value) => serializer.serialize_some(&**value),
            Node::UnitStruct(name) => serializer.serialize_unit_struct(*name),
            Node::NewtypeStruct(name, value) => serializer.serialize_newtype_struct(*name, &**value),
            Node::TupleStruct(name, items) => {
                let mut tuple = serializer.serialize_tuple_struct(*name, items.len())?;
                for item in items {
                    tuple.serialize_field(item)?;
                }
                tuple.end()
            }
            Node::Struct(name, fields) => {
                let mut fields_of = serializer.serialize_struct(*name, fields.len())?;
                for (key, field) in fields {
                    fields_of.serialize_field(*key, field)?;
                }
                fields_of.end()
            }
            Node::UnitVariant(v) => serializer.serialize_unit_variant(v.name, v.index, v.variant),
            Node::NewtypeVariant(v, value) => serializer.serialize_newtype_variant(v.name, v.index, v.variant, &**value),
            Node::TupleVariant(v, items) => {
                let mut tuple = serializer.serialize_tuple_variant(v.name, v.index, v.variant, items.len())?;
                for item in items {
                    tuple.serialize_field(item)?;
                }
                tuple.end()
            }
            Node::StructVariant(v, fields) => {
                let mut fields_of = serializer.serialize_struct_variant(v.name, v.index, v.variant, fields.len())?;
                for (key, field) in fields {
                    fields_of.serialize_field(*key, field)?;
                }
                fields_of.end()
            }
            Node::Seq(items) => {
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            Node::Tuple(items) => {
                let mut tuple = serializer.serialize_tuple(items.len())?;
                for item in items {
                    tuple.serialize_element(item)?;
                }
                tuple.end()
            }
            Node::Map(entries) => {
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (key, value) in entries {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
            Node::Splice => serializer.serialize_str(SPLICE),
        }
    }
}

/// Why a value couldn't be serialized into a [`Node`].
#[derive(Clone, Debug, PartialEq)]
struct NodeError(String);
impl Display for NodeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for NodeError {}
impl ser::Error for NodeError {
    fn custom<T: Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

/// Serializes a value into a [`Node`].
struct NodeSerializer;

/// The items of a sequence, a tuple, a tuple struct or a tuple variant, while they are serialized.
struct Items {
    kind: ItemsKind,
    items: Vec<Node>,
}
enum ItemsKind {
    Seq,
    Tuple,
    TupleStruct(&'static str),
    TupleVariant(Variant),
}
impl Items {
    fn new(kind: ItemsKind, len: usize) -> Self {
        Self { kind, items: Vec::with_capacity(len) }
    }
    fn push<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        self.items.push(value.serialize(NodeSerializer)?);
        Ok(())
    }
    fn node(self) -> Node {
        match self.kind {
            ItemsKind::Seq => Node::Seq(self.items),
            ItemsKind::Tuple => Node::Tuple(self.items),
            ItemsKind::TupleStruct(name) => Node::TupleStruct(name, self.items),
            ItemsKind::TupleVariant(variant) => Node::TupleVariant(variant, self.items),
        }
    }
}
impl ser::SerializeSeq for Items {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        self.push(value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}
impl ser::SerializeTuple for Items {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        self.push(value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}
impl ser::SerializeTupleStruct for Items {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        self.push(value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}
impl ser::SerializeTupleVariant for Items {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        self.push(value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}

/// The fields of a struct or of a struct variant, while they are serialized.
struct Fields {
    /// The name of the struct, or its variant.
    kind: Result<&'static str, Variant>,
    fields: Vec<(&'static str, Node)>,
}
impl Fields {
    fn push<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) -> Result<(), NodeError> {
        self.fields.push((key, value.serialize(NodeSerializer)?));
        Ok(())
    }
    fn node(self) -> Node {
        match self.kind {
            Ok(name) => Node::Struct(name, self.fields),
            Err(variant) => Node::StructVariant(variant, self.fields),
        }
    }
}
impl ser::SerializeStruct for Fields {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) -> Result<(), NodeError> {
        self.push(key, value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}
impl ser::SerializeStructVariant for Fields {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) -> Result<(), NodeError> {
        self.push(key, value)
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(self.node())
    }
}

/// The entries of a map, while they are serialized: the key waits for its value.
struct Entries {
    entries: Vec<(Node, Node)>,
    key: Option<Node>,
}
impl ser::SerializeMap for Entries {
    type Ok = Node;
    type Error = NodeError;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), NodeError> {
        self.key = Some(key.serialize(NodeSerializer)?);
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), NodeError> {
        let key = self.key.take().ok_or_else(|| NodeError("a value of a map without its key".to_owned()))?;
        self.entries.push((key, value.serialize(NodeSerializer)?));
        Ok(())
    }
    fn end(self) -> Result<Node, NodeError> {
        Ok(Node::Map(self.entries))
    }
}

impl Serializer for NodeSerializer {
    type Ok = Node;
    type Error = NodeError;
    type SerializeSeq = Items;
    type SerializeTuple = Items;
    type SerializeTupleStruct = Items;
    type SerializeTupleVariant = Items;
    type SerializeMap = Entries;
    type SerializeStruct = Fields;
    type SerializeStructVariant = Fields;

    fn serialize_bool(self, value: bool) -> Result<Node, NodeError> {
        Ok(Node::Bool(value))
    }
    fn serialize_i8(self, value: i8) -> Result<Node, NodeError> {
        Ok(Node::Signed(value as i128, 8))
    }
    fn serialize_i16(self, value: i16) -> Result<Node, NodeError> {
        Ok(Node::Signed(value as i128, 16))
    }
    fn serialize_i32(self, value: i32) -> Result<Node, NodeError> {
        Ok(Node::Signed(value as i128, 32))
    }
    fn serialize_i64(self, value: i64) -> Result<Node, NodeError> {
        Ok(Node::Signed(value as i128, 64))
    }
    fn serialize_i128(self, value: i128) -> Result<Node, NodeError> {
        Ok(Node::Signed(value, 128))
    }
    fn serialize_u8(self, value: u8) -> Result<Node, NodeError> {
        Ok(Node::Unsigned(value as u128, 8))
    }
    fn serialize_u16(self, value: u16) -> Result<Node, NodeError> {
        Ok(Node::Unsigned(value as u128, 16))
    }
    fn serialize_u32(self, value: u32) -> Result<Node, NodeError> {
        Ok(Node::Unsigned(value as u128, 32))
    }
    fn serialize_u64(self, value: u64) -> Result<Node, NodeError> {
        Ok(Node::Unsigned(value as u128, 64))
    }
    fn serialize_u128(self, value: u128) -> Result<Node, NodeError> {
        Ok(Node::Unsigned(value, 128))
    }
    fn serialize_f32(self, value: f32) -> Result<Node, NodeError> {
        Ok(Node::Float(value as f64, true))
    }
    fn serialize_f64(self, value: f64) -> Result<Node, NodeError> {
        Ok(Node::Float(value, false))
    }
    fn serialize_char(self, value: char) -> Result<Node, NodeError> {
        Ok(Node::Char(value))
    }
    fn serialize_str(self, value: &str) -> Result<Node, NodeError> {
        Ok(Node::Str(value.to_owned()))
    }
    fn serialize_bytes(self, value: &[u8]) -> Result<Node, NodeError> {
        Ok(Node::Bytes(value.to_vec()))
    }
    fn serialize_none(self) -> Result<Node, NodeError> {
        Ok(Node::None)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Node, NodeError> {
        Ok(Node::Some(Box::new(value.serialize(NodeSerializer)?)))
    }
    fn serialize_unit(self) -> Result<Node, NodeError> {
        Ok(Node::Unit)
    }
    fn serialize_unit_struct(self, name: &'static str) -> Result<Node, NodeError> {
        Ok(Node::UnitStruct(name))
    }
    fn serialize_unit_variant(self, name: &'static str, index: u32, variant: &'static str) -> Result<Node, NodeError> {
        Ok(Node::UnitVariant(Variant { name, index, variant }))
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, name: &'static str, value: &T) -> Result<Node, NodeError> {
        Ok(Node::NewtypeStruct(name, Box::new(value.serialize(NodeSerializer)?)))
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, name: &'static str, index: u32, variant: &'static str, value: &T) -> Result<Node, NodeError> {
        Ok(Node::NewtypeVariant(Variant { name, index, variant }, Box::new(value.serialize(NodeSerializer)?)))
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Items, NodeError> {
        Ok(Items::new(ItemsKind::Seq, len.unwrap_or(0)))
    }
    fn serialize_tuple(self, len: usize) -> Result<Items, NodeError> {
        Ok(Items::new(ItemsKind::Tuple, len))
    }
    fn serialize_tuple_struct(self, name: &'static str, len: usize) -> Result<Items, NodeError> {
        Ok(Items::new(ItemsKind::TupleStruct(name), len))
    }
    fn serialize_tuple_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Items, NodeError> {
        Ok(Items::new(ItemsKind::TupleVariant(Variant { name, index, variant }), len))
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Entries, NodeError> {
        Ok(Entries { entries: Vec::with_capacity(len.unwrap_or(0)), key: None })
    }
    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Fields, NodeError> {
        Ok(Fields { kind: Ok(name), fields: Vec::with_capacity(len) })
    }
    fn serialize_struct_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<Fields, NodeError> {
        Ok(Fields { kind: Err(Variant { name, index, variant }), fields: Vec::with_capacity(len) })
    }
}

/// The name of a part, in its parent.
#[derive(Clone, Copy, Debug)]
enum Label<'a> {
    /// The whole value, named.
    Name(&'a str),
    Field(&'static str),
    Index(usize),
    /// A value of a map: its key.
    Key(&'a Node),
    /// What an `Option`, a newtype or a variant wraps: shown in its place.
    Wrapped,
}
impl Display for Label<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Label::Name(name) => f.write_str(name),
            Label::Field(name) => f.write_str(name),
            Label::Index(index) => write!(f, "{index}"),
            Label::Key(Node::Str(key)) => f.write_str(key),
            Label::Key(key) => write!(f, "{}", Shown(key)),
            Label::Wrapped => Ok(()),
        }
    }
}

/// A part, as shown in a tree: its value, or what it is (its type, its variant, its number of items).
struct Shown<'a>(&'a Node);
impl Display for Shown<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Node::Unit => f.write_str("()"),
            Node::Bool(value) => write!(f, "{value}"),
            Node::Signed(value, _) => write!(f, "{value}"),
            Node::Unsigned(value, _) => write!(f, "{value}"),
            Node::Float(value, true) => write!(f, "{:?}", *value as f32),
            Node::Float(value, false) => write!(f, "{value:?}"),
            Node::Char(value) => write!(f, "{value:?}"),
            Node::Str(value) => write!(f, "{value:?}"),
            Node::Bytes(value) => write!(f, "{} bytes", value.len()),
            Node::None => f.write_str("None"),
            Node::Some(value) => write!(f, "Some({})", Shown(value)),
            Node::UnitStruct(name) => f.write_str(name),
            Node::NewtypeStruct(name, value) => write!(f, "{name}({})", Shown(value)),
            Node::TupleStruct(name, _) | Node::Struct(name, _) => f.write_str(name),
            Node::UnitVariant(v) | Node::TupleVariant(v, _) | Node::StructVariant(v, _) => f.write_str(v.variant),
            Node::NewtypeVariant(v, value) => write!(f, "{}({})", v.variant, Shown(value)),
            Node::Seq(items) => write!(f, "[{}]", items.len()),
            Node::Tuple(items) => write!(f, "({})", items.len()),
            Node::Map(entries) => write!(f, "{{{}}}", entries.len()),
            Node::Splice => f.write_str("..."),
        }
    }
}

/// What wraps a value shown in its place: `Some`, the name of a newtype, of a variant.
struct Wrappers<'a>(&'a Node);
impl Display for Wrappers<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut node = self.0;
        let mut first = true;
        while let Some(wrapped) = node.wrapped() {
            let name = match node {
                Node::NewtypeStruct(name, _) => *name,
                Node::NewtypeVariant(v, _) => v.variant,
                _ => "Some",
            };
            if !first {
                f.write_str(" ")?;
            }
            f.write_str(name)?;
            first = false;
            node = wrapped;
        }
        Ok(())
    }
}

/// Where a part is in its value: `player.items[2]`.
struct PathShown<'a>(&'a Node, &'a [usize]);
impl Display for PathShown<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut node = self.0;
        let mut empty = true;
        for &index in self.1 {
            let Some((label, child)) = node.child(index) else { break };
            match label {
                Label::Field(name) if empty => f.write_str(name)?,
                Label::Field(name) => write!(f, ".{name}")?,
                Label::Index(index) => write!(f, "[{index}]")?,
                Label::Key(key) => write!(f, "[{}]", Shown(key))?,
                Label::Name(_) | Label::Wrapped => {}
            }
            empty &= matches!(label, Label::Wrapped);
            node = child;
        }
        if empty { f.write_str("The whole value") } else { Ok(()) }
    }
}

/// Draws the editor of `node` named `label`: its parts in a [`UiCollapsing`] (open the first time if `open`), or the editor of
/// its value. What was edited goes in `edit`: the path of the part, and its new text in RON.
fn inspect<D: UiDrawer>(ui: &mut D, label: Label<'_>, node: &Node, path: &mut Vec<usize>, open: bool, edit: &mut Option<(Vec<usize>, String)>) {
    let depth = path.len();
    let mut inner = node;
    while let Some(wrapped) = inner.wrapped() {
        path.push(0);
        inner = wrapped;
    }
    let wrapped = path.len() > depth;
    if inner.is_composite() {
        let open_id = ui.ui_next_id();
        let mut open = ui.with_ui(|ui| ui.memory.numbers.get(&open_id).copied()).map_or(open, |open| open > 0.5);
        let header = match label {
            Label::Name(name) => ui.ui_str(name),
            _ => ui.ui_str(ui_format!("{label}: {}", Shown(node))),
        };
        if let Some(mut parts) = UiCollapsing::new(UiText::new(header)).show(ui, &mut open) {
            for index in 0..inner.len() {
                let Some((label, child)) = inner.child(index) else { break };
                path.push(index);
                parts.ui_id(index);
                inspect(&mut *parts, label, child, path, false, edit);
                path.pop();
            }
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(open_id, if open { 1. } else { 0. }));
    } else {
        let mut row = if wrapped { ui.ui_property(ui_format!("{label} ({})", Wrappers(node))) } else { ui.ui_property(label) };
        if let Some(text) = leaf_editor(&mut *row, inner) {
            *edit = Some((path.clone(), text));
        }
    }
    path.truncate(depth);
}

/// The editor of a value without parts: gives its new text in RON, when it was edited.
fn leaf_editor<D: UiDrawer>(ui: &mut D, node: &Node) -> Option<String> {
    let digits: fn(char) -> bool = |c| c.is_ascii_digit() || c == '-';
    match node {
        Node::Bool(value) => {
            let mut value = *value;
            ui.ui_checkbox(&mut value, "").value.then(|| value.to_string())
        }
        Node::Signed(value, bits) if value.unsigned_abs() <= EXACT as u128 => {
            let half = if *bits >= 64 { EXACT } else { (1i128 << (bits - 1)).min(EXACT) };
            number(ui, *value as float, -half as float, (half - 1) as float, Continuity::Discrete).map(|value| (value as i128).to_string())
        }
        Node::Unsigned(value, bits) if *value <= EXACT as u128 => {
            let max = if *bits >= 64 { EXACT as u128 } else { ((1u128 << bits) - 1).min(EXACT as u128) };
            number(ui, *value as float, 0., max as float, Continuity::Discrete).map(|value| (value.max(0.) as u128).to_string())
        }
        // Too big to be exact in a number input.
        Node::Signed(value, _) => kept_text(ui, value, UiTextInput::new().with_filter(digits)),
        Node::Unsigned(value, _) => kept_text(ui, value, UiTextInput::new().with_filter(digits)),
        Node::Float(value, single) => {
            let value = number(ui, *value as float, float::MIN, float::MAX, Continuity::Continuous)?;
            if *single { (value as f32).to_ron() } else { (value as f64).to_ron() }.ok()
        }
        Node::Char(value) => kept_text(ui, value, UiTextInput::new().with_max_chars(1))?.chars().next().and_then(|c| c.to_ron().ok()),
        Node::Str(value) => kept_text(ui, value, UiTextInput::new())?.to_ron().ok(),
        // Another variant without data: its name, as it is written in RON.
        Node::UnitVariant(v) => kept_text(ui, v.variant, UiTextInput::new().with_filter(|c| c.is_alphanumeric() || c == '_')),
        _ => {
            let shown = ui.ui_str(Shown(node));
            ui.ui_add(UiText::caption(shown));
            None
        }
    }
}

/// A [`UiNumberInput`] all the width left: gives its new value, when it changed.
fn number<D: UiDrawer>(ui: &mut D, value: float, min: float, max: float, continuity: Continuity) -> Option<float> {
    ui.ui_set_next_size(UiVec::ZERO);
    let output = UiNumberInput::new(value).with_range(min, max).with_continuity(continuity).show(ui).value;
    output.changed.then_some(output.value)
}

/// `input` all the width left, showing `shown`: what is typed in it is kept while it is focused, even when it doesn't
/// deserialize (it may not be complete yet). Gives the text typed, when it changed.
fn kept_text<D: UiDrawer>(ui: &mut D, shown: impl Display, input: UiTextInput) -> Option<String> {
    ui.ui_set_next_size(UiVec::ZERO);
    let field = ui.ui_next_id();
    let kept = ui.with_ui(|ui| ui.memory.texts.remove(&field));
    let mut text = kept.unwrap_or_else(|| shown.to_string());
    let edited = input.show(ui, &mut text).value;
    let typed = edited.changed.then(|| text.clone());
    if edited.focused {
        ui.with_ui(|ui| ui.memory.texts.insert(field, text));
    }
    typed
}

/// Shows why the last edit of the value `name` didn't deserialize, in a toast: a single one for each value, changed at each
/// edit. `None`: removes it (the last edit was applied).
fn error_toast<D: UiDrawer>(ui: &mut D, name: &str, error: Option<&str>) {
    let style = ui.ui_style();
    let duration = style.popup.toast_time;
    // On half of the screen at most.
    let text = error.map(|error| wrapped(&*ui, &format!("{name}: {error}"), ui.ui_world(&style.text.body), ui.ui_root().size.x * 0.5));
    ui.with_ui(|ui| {
        let memory = &mut ui.memory;
        let of_value = |toast: &UiToast| toast.text.strip_prefix(name).is_some_and(|rest| rest.starts_with(": "));
        let index = memory.toasts.iter().position(of_value);
        match (index, text) {
            (Some(index), Some(text)) => {
                let toast = &mut memory.toasts[index];
                toast.text = text;
                toast.since = memory.time;
            }
            (None, Some(text)) => memory.toasts.push(UiToast { text, since: memory.time, duration }),
            (Some(index), None) => {
                memory.toasts.remove(index);
            }
            (None, None) => {}
        }
    });
}

/// Draws a part of the tree of a [`UiSerdeEditor`]: a header for `node` named `label` (`None`: the whole value), and its
/// children while it is open. A click on a header puts the path of its part in `clicked`.
fn tree_node<D: UiDrawer>(ui: &mut D, label: Option<Label<'_>>, node: &Node, path: &mut Vec<usize>, selected: &[usize], clicked: &mut Option<Vec<usize>>) {
    let depth = path.len();
    let is_selected = path.as_slice() == selected;
    let mut inner = node;
    while let Some(wrapped) = inner.wrapped() {
        path.push(0);
        inner = wrapped;
    }
    let composite = inner.is_composite();
    let open_id = ui.ui_next_id();
    let mut open = ui.with_ui(|ui| ui.memory.numbers.get(&open_id).copied()).map_or(depth == 0, |open| open > 0.5);
    let header = match label {
        Some(label) => ui.ui_str(ui_format!("{label}: {}", Shown(node))),
        None => ui.ui_str(Shown(node)),
    };
    let collapsing = UiCollapsing::new(UiText::new(header)).with_leaf(!composite).with_selected(is_selected);
    {
        let (interaction, parts) = collapsing.show_with_header(ui, &mut open);
        if interaction.is_clicked() {
            *clicked = Some(path[..depth].to_vec());
        }
        if let Some(mut parts) = parts {
            for index in 0..inner.len() {
                let Some((label, child)) = inner.child(index) else { break };
                path.push(index);
                parts.ui_id(index);
                tree_node(&mut *parts, Some(label), child, path, selected, clicked);
                path.pop();
            }
        }
    }
    ui.with_ui(|ui| ui.memory.numbers.insert(open_id, if open { 1. } else { 0. }));
    path.truncate(depth);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Shape {
        Dot,
        Circle(f32),
        Rect(f32, f32),
        Poly { sides: u8, size: f64 },
    }
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Meters(f32);
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Marker;
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Player {
        name: String,
        life: i32,
        alive: bool,
        letter: char,
        pos: (f32, f32),
        shapes: Vec<Shape>,
        weapon: Option<String>,
        height: Meters,
        marker: Marker,
        scores: BTreeMap<String, u64>,
        id: u64,
    }
    fn player() -> Player {
        Player {
            name: "Ferris \"the crab\"".to_owned(),
            life: -3,
            alive: true,
            letter: 'x',
            pos: (1.5, -2.25),
            shapes: vec![Shape::Dot, Shape::Circle(2.), Shape::Rect(1., 3.), Shape::Poly { sides: 6, size: 0.1 }],
            weapon: Some("sword".to_owned()),
            height: Meters(1.8),
            marker: Marker,
            scores: BTreeMap::from([("a".to_owned(), 1), ("b".to_owned(), u64::MAX)]),
            id: u64::MAX - 1,
        }
    }

    #[test]
    fn nodes_are_written_back_as_the_value() {
        let player = player();
        let node = Node::of(&player).unwrap();
        for format in UiSerdeFormat::ALL {
            assert_eq!(format.encode(&node), format.encode(&player), "{format:?}");
            assert_eq!(format.decode::<Player>(&format.encode(&node).unwrap()), Ok(player.clone()), "{format:?}");
        }
    }

    #[test]
    fn a_part_is_replaced_by_its_text() {
        let player = player();
        let mut node = Node::of(&player).unwrap();
        let edited: Player = node.splice(&[1], "42", UiSerdeFormat::Ron).unwrap();
        assert_eq!(edited, Player { life: 42, ..player.clone() });

        let edited: Player = node.splice(&[5, 0], "poly(sides: 3, size: 2.0)", UiSerdeFormat::Ron).unwrap();
        assert_eq!(edited.shapes[0], Shape::Poly { sides: 3, size: 2. });
        let edited: Player = node.splice(&[5, 2], r#"{"rect": [4.0, 5.0]}"#, UiSerdeFormat::Json).unwrap();
        assert_eq!(edited.shapes[2], Shape::Rect(4., 5.));
        // Inside an `Option`, and a value of a map.
        let edited: Player = node.splice(&[6, 0], r#""axe""#, UiSerdeFormat::Ron).unwrap();
        assert_eq!(edited.weapon.as_deref(), Some("axe"));
        let edited: Player = node.splice(&[6], "None", UiSerdeFormat::Ron).unwrap();
        assert_eq!(edited.weapon, None);
        let edited: Player = node.splice(&[9, 1], "7", UiSerdeFormat::Json).unwrap();
        assert_eq!(edited.scores["b"], 7);
        // The whole value.
        let whole = player.to_ron().unwrap().replace("-3", "12");
        let edited: Player = node.splice(&[], &whole, UiSerdeFormat::Ron).unwrap();
        assert_eq!(edited.life, 12);
        // Unchanged by the edits.
        assert_eq!(node, Node::of(&player).unwrap());
    }

    #[test]
    fn a_wrong_text_is_an_error() {
        let player = player();
        let mut node = Node::of(&player).unwrap();
        assert!(node.splice::<Player>(&[1], "\"not a number\"", UiSerdeFormat::Ron).is_err());
        assert!(node.splice::<Player>(&[1], "4 2", UiSerdeFormat::Json).is_err());
        assert!(node.splice::<Player>(&[5, 0], "triangle", UiSerdeFormat::Ron).is_err());
        assert!(node.splice::<Player>(&[42], "1", UiSerdeFormat::Ron).is_err());
        assert_eq!(node, Node::of(&player).unwrap());
    }

    #[test]
    fn errors_say_why_without_where() {
        let mut node = Node::of(&player()).unwrap();
        let ron = node.splice::<Player>(&[5, 0], "triangle", UiSerdeFormat::Ron).unwrap_err();
        assert!(ron.starts_with("Unexpected variant named `triangle`"), "{ron}");
        let json = node.splice::<Player>(&[1], "\"x\"", UiSerdeFormat::Json).unwrap_err();
        assert_eq!(json, "invalid type: string \"x\", expected i32");
    }

    #[test]
    fn parts_are_shown() {
        let node = Node::of(&player()).unwrap();
        assert_eq!(PathShown(&node, &[]).to_string(), "The whole value");
        assert_eq!(PathShown(&node, &[5, 3, 0]).to_string(), "shapes[3].sides");
        assert_eq!(PathShown(&node, &[6, 0]).to_string(), "weapon");
        assert_eq!(PathShown(&node, &[9, 1]).to_string(), "scores[\"b\"]");
        assert_eq!(Shown(node.at(&[5, 1]).unwrap()).to_string(), "circle(2.0)");
        assert_eq!(Shown(node.at(&[7]).unwrap()).to_string(), "Meters(1.8)");
        assert_eq!(Wrappers(node.at(&[6]).unwrap()).to_string(), "Some");
    }
}
