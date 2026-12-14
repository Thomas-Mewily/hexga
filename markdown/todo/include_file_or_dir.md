for FileSystem read, make a fn

intern_bytes<P>(&self, at: P, bytes: Cow<'static, [u8]>) -> IoResult where P: AsRef<Path>
and
intern_files<P>(&self, at: P, file: File<Cow<'static, [u8]>>) -> IoResult;

File and Asset should include

map_on_file!("my_file.png (extension not resolved)",
    // similar to other map_on_macro but called with the file
);
and
map_on_dir!("dir directory",
    // similar to other map_on_macro but called with every file inside the dir
);

make some macro include_file!("my_file.png (extension not resolved)")
and inclde_dir include_dir!("my_file.png (extension not resolved)")

To easily intern some data into the current Fs. (ex: for wasm).
That way in main I can do somethings like include_dir!("asset"); and the Fs will work for web. (by default the Fs for web should be in memory/ram).




