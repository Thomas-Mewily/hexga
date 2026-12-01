🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa Compress

Serde strategies to serialize an iterator or a slice, chosen with a zero sized marker:

- `CompressNone`: as is, a sequence of the values, uncompressed.
- Indexed with a palette of the unique values, `{ values, indices }`: smaller when the values repeat (the tiles of a map, the cells of a grid...).
  For images, prefer `hexga_image`.
  Each index is written with the smallest unsigned integer that fits the palette: `u8`, `u16`, `u32` or `u64`.
  The indexed strategies only differ by how they find the unique values, so they share the same format:
  (`n` values, `k` unique ones)
  - `CompressIndexedHash`: `Eq + Hash`, a hash map, `O(n)` on average.
  - `CompressIndexedOrd`: `Ord`, a binary search, `O(n * log(k) + k^2)`.
  - `CompressIndexedPartialOrd`: `PartialOrd`, a binary search that also works for floats, `O(n * log(k) + k^2)`, a good compromise to support as many type while having a good performance. 
  - `CompressIndexedEq`: `PartialEq` only, a linear search, `O(n * k)` (the slowest).

```rust
use hexga_compress::*;

let tiles = vec![0u32, 0, 0, 7, 7, 0, 0, 0];
let json = serde_json::to_string(&Compressed::<_, CompressIndexedHash>::new(&tiles)).unwrap();
assert_eq!(json, r#"{"values":[0,7],"indices":[0,0,0,1,1,0,0,0]}"#);

let back: Decompressed<u32, CompressIndexedHash> = serde_json::from_str(&json).unwrap();
assert_eq!(back.values, tiles);
```
