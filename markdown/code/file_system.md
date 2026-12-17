# Crossplatform FileSystem

update the filesystem



Make a cfg flags: 


- `fs_crossplatform` impl `fs_crossplatform_name` and `fs_crossplatform_len` (set by default)
- `fs_crossplatform_len` check that the len of every path is valid for most platform (255 bytes max?)
- `fs_crossplatform_name` (default=true), when enabled, check for invalid file/folder name (like "CON", "PRN"... for window, empty file/dir name, `\0`, bascially an intersection of all system). Also expose that constant [&Path] somewhere

- `fs_atomic_create`: (set by default) creating file is now atomic. The trick is to create a temporary file, then rename it, because renaming is atomic
- `fs_backup_corrupted`: (set by default) if there a corrupted file in:

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it will be **silently overwritten** with the init value.
    /// Use [`Self::try_load_or_create`] to avoid silently override a badly encoded file.
    ///
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load(path) {
            Ok(v) => v,
            Err(_) => {
                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn(Some(path.to_path_buf()), |_| {
                    need_save = true;
                    Ok(init())
                })
                .expect("invalid path");
                if need_save {
                    let _ = fs_value.save_forced();
                }
                fs_value
            }
        }
    }

instead of overriding it, move it to a


`.corrupted` directory in the same folder. (make a constant for the name)
When moving, create a directory with the filename, then a folder with the timestamp, then move the file inside. This way doing this operation multiple time (loading the same corrupted file) should store all corrupted (with different timestamp).


Also expose fn with default impl:
- remove/delete all `.corrupted` directory inside a path. fn delete_corrupted_file(Path)
- remove/delete all `.tmp` directory inside a path. fn delete_tmp_file(Path)
- create a temporary file inside a path. (if the path is a prefix of the native OS way to get a tempoary file, should be inside the native OS temporary file. if not) (there always an api I guess to get a path with an extension with the timestamp, random number, I guess add another one for a quick random name ?)