//! Writing the fields of a struct: the ones that say nothing are left out of the formats made to be read, but a binary
//! one needs all of them, in order.
use super::*;
use serde::ser::SerializeStruct;

/// Writes the field when `write`, else tells it is left out.
pub(crate) fn serialize_field_if<S, T>(fields: &mut S, name: &'static str, value: &T, write: bool) -> Result<(), S::Error>
where
    S: SerializeStruct,
    T: Serialize + ?Sized,
{
    match write {
        true => fields.serialize_field(name, value),
        false => fields.skip_field(name),
    }
}

/// An optional name. With `all` (a binary format), written as an `Option`. Else as a plain text (`default: "idle"`, not
/// `default: Some("idle")`), and left out when there is none.
pub(crate) fn serialize_name<S>(fields: &mut S, field: &'static str, name: &Option<String>, all: bool) -> Result<(), S::Error>
where
    S: SerializeStruct,
{
    match name {
        _ if all => fields.serialize_field(field, name),
        Some(name) => fields.serialize_field(field, name),
        None => fields.skip_field(field),
    }
}

/// Reads what [`serialize_name`] writes (and `Some("idle")`).
pub(crate) fn optional_name<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    enum Name {
        Text(String),
        Option(Option<String>),
    }
    if !deserializer.is_human_readable() {
        return Option::deserialize(deserializer);
    }
    Ok(match Name::deserialize(deserializer)? {
        Name::Text(name) => Some(name),
        Name::Option(name) => name,
    })
}
