use hexga_io::{FsDebugTreeConfig, FsMemory, prelude::*};

#[test]
fn tree_is_sorted_recursive_and_configurable() -> IoResult {
    let fs = FsMemory::default();
    fs.write_bytes_at("root/z.txt", b"abc".as_slice())?;
    fs.write_bytes_at("root/a/nested.txt", b"x".as_slice())?;
    assert_eq!(fs.debug_tree("root")?, "root/\n├── a/\n│   └── nested.txt\n└── z.txt\n");
    assert_eq!(fs.debug_tree_with("root", FsDebugTreeConfig { max_depth: Some(1), show_size: true })?,
        "root/\n├── a/\n└── z.txt (3 bytes)\n");
    Ok(())
}
