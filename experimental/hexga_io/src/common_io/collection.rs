use super::*;

/// A file system is a collection of files, indexed by their (resolved) path:
/// - [`Get::get`] / [`TryGet::try_get`] read the file (in the [current sandbox](IoSandbox::current)),
/// - [`Get::contains`] check if the file exist, without reading it.
///
/// [`Remove`] is not implemented, because it would conflict with [`FileSystemWrite::remove`].
macro_rules! impl_file_system_collection {
    ($($fs:ty),*) => {
        $(
            impl Collection<[u8]> for $fs {
                type Ref<'a>
                    = Cow<'static, [u8]>
                where
                    Self: 'a,
                    [u8]: 'a;
            }

            impl<P: AsRef<Path>> CollectionIndex<P> for $fs {
                type Output = [u8];
                type Ref<'a>
                    = Cow<'static, [u8]>
                where
                    Self: 'a,
                    Self::Output: 'a;
            }

            impl<P: AsRef<Path>> Get<P> for $fs {
                /// Read the file at the resolved path.
                fn get<'a>(&'a self, path: P) -> Option<Self::Ref<'a>>
                where
                    Self::Output: 'a,
                {
                    self.clone().read_bytes(path).ok()
                }

                /// Check if a file exist at the resolved path, without reading it.
                fn contains(&self, path: P) -> bool {
                    self.clone().exist(path)
                }

                fn is_index_valid(&self, path: P) -> bool {
                    self.contains(path)
                }

                fn is_index_invalid(&self, path: P) -> bool {
                    !self.contains(path)
                }
            }

            impl<P: AsRef<Path>> TryGet<P> for $fs {
                type Error = IoError;

                /// Read the file at the resolved path.
                fn try_get<'a>(&'a self, path: P) -> Result<Self::Ref<'a>, Self::Error>
                where
                    Self::Output: 'a,
                {
                    self.clone().read_bytes(path)
                }
            }
        )*
    };
}
impl_file_system_collection!(Io);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_system_collection() {
        let dir = PathBuf::from("_tmp").join("hexga_io_tests").join("file_system_collection");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.txt"), "hello").unwrap();

        assert_eq!(Io.get(dir.join("a.txt")).as_deref(), Some(b"hello".as_slice()));
        // The path is resolved
        assert_eq!(Io.get(dir.join("a")).as_deref(), Some(b"hello".as_slice()));
        assert!(Io.contains(dir.join("a")));

        assert!(Io.get(dir.join("b.txt")).is_none());
        assert!(!Io.contains(dir.join("b.txt")));
        assert!(Io.try_get(dir.join("b.txt")).is_err());
    }
}
