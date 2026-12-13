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
