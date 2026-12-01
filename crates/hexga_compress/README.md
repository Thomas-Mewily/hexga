🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa Compress

Serde strategies to serialize a slice, chosen with a zero sized marker:

- `CompressNone`: as is, a sequence of the values.
- Indexed with a palette of the unique values, `{ palette, indices }`: smaller when the values repeat (the tiles of a map, the pixels of a pixel art...).
  The indices use the smallest unsigned integer that fits the palette (`u8` up to 256 unique values).
  The indexed strategies only differ by how they find the unique values, so they share the same format:
  - `CompressIndexedEq`: `PartialEq` only, a linear search (the slowest).
  - `CompressIndexedHash`: `Eq + Hash`, a hash map.
  - `CompressIndexedOrd`: `Ord`, a binary search.
  - `CompressIndexedPartialOrd`: `PartialOrd`, a binary search that also works for floats.

```rust
use hexga_compress::*;

let tiles = vec![0u32, 0, 0, 7, 7, 0, 0, 0];
let json = serde_json::to_string(&Compressed::<_, CompressIndexedHash>::new(&tiles)).unwrap();
assert_eq!(json, r#"{"palette":[0,7],"indices":[0,0,0,1,1,0,0,0]}"#);

let back: Decompressed<u32, CompressIndexedHash> = serde_json::from_str(&json).unwrap();
assert_eq!(back.values, tiles);
```
