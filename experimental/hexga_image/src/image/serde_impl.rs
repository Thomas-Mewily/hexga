use super::*;
use hexga_encoding::{BytesVisitor, FromUrl, ToUrl, LoadPolicy, SavePolicy};

// Todo : check https://github.com/RReverser/serde-ndim/tree/main
// Support nested array during deserialization

/// The view serialized by `SerdeImage`: a data URL of the image file, in the prefered extension (png).
#[doc(hidden)]
pub struct ImageSerializeView<'a, G>(pub &'a G);

impl<'a, C, Idx, A: Allocator> SerializePolicy<&'a ImageBaseOf<C, Idx, A>> for SerdeImage
where
    Idx: Integer,
{
    type View = ImageSerializeView<'a, ImageBaseOf<C, Idx, A>>;
    fn view(image: &'a ImageBaseOf<C, Idx, A>) -> Self::View {
        ImageSerializeView(image)
    }
}

impl<'a, C, Idx, A: Allocator> Serialize for ImageSerializeView<'a, ImageBaseOf<C, Idx, A>>
where
    Idx: Integer,
    SerdeImage: SavePolicy<ImageBaseOf<C, Idx, A>>,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        use serde::ser::Error;

        let extension = <ImageBaseOf<C, Idx, A>>::save_prefered_extension();
        if serializer.is_human_readable() {
            serializer.serialize_str(&self.0.to_url(extension).map_err(Ser::Error::custom)?)
        } else {
            serializer.serialize_bytes(&self.0.to_url_bin(extension).map_err(Ser::Error::custom)?)
        }
    }
}

impl<'de, C, Idx, A: Allocator> DeserializePolicy<'de, ImageBaseOf<C, Idx, A>> for SerdeImage
where
    Idx: Integer,
    SerdeImage: LoadPolicy<ImageBaseOf<C, Idx, A>>,
{
    fn deserialize<De>(deserializer: De) -> Result<ImageBaseOf<C, Idx, A>, De::Error>
    where
        De: Deserializer<'de>,
    {
        use serde::de::Error;

        if deserializer.is_human_readable() {
            let url = String::deserialize(deserializer)?;
            ImageBaseOf::<C, Idx, A>::from_url(&url).map_err(De::Error::custom)
        } else {
            let bytes = deserializer.deserialize_byte_buf(BytesVisitor)?;
            ImageBaseOf::<C, Idx, A>::from_bin_url(&bytes)
                // Raw bytes of an image file
                .or_else(|_| ImageBaseOf::<C, Idx, A>::load_from_bytes_with_extension(&bytes, None))
                .map_err(De::Error::custom)
        }
    }
}