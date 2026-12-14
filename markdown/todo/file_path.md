for FileSystem read, make a fn

intern_bytes<P>(&self, at: P, bytes: Cow<'static, [u8]>) -> IoResult where P: AsRef<Path>
and
intern_files<P>(&self, at: P, file: File<Cow<'static, [u8]>>) -> IoResult;

File and Asset should include

make some macro include_file!
and inclde_dir

 to intern