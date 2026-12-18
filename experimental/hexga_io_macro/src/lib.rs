//! Proc macros for `hexga_io`: embed files in the binary. Use them from `hexga_io` (or `hexga_asset`, `hexga`).
//!
//! The compile time paths are relative to the folder of the crate that calls the macro (its `Cargo.toml`), like the
//! [`include_dir`](https://docs.rs/include_dir) crate. They are used as they are: their extension is not resolved.
//!
//! Each embedded file is read with [`include_bytes!`]: editing it rebuilds the crate. Adding or removing a file
//! of an embedded directory doesn't (a proc macro can't watch a directory yet): touch the source that calls the macro.
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Literal, Span, TokenStream as TokenStream2, TokenTree};
use quote::quote;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use syn::{
    Expr, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

/// Calls a macro with the path of the file, its bytes and its `IoMetadata` (its size and times at compile time):
/// `my_macro!("path", include_bytes!(...), IoMetadata::new(...))`.
///
/// Like `map_on!` of `hexga_map_on`: the macro can be a name (followed by extra arguments, given after the metadata),
/// or the arms of a `macro_rules!`.
///
/// ```ignore
/// macro_rules! logo {
///     ($path:literal, $bytes:expr, $fs_meta:expr) => {
///         static LOGO: &[u8] = $bytes;
///     };
/// }
/// map_on_file!("asset/logo.png", logo);
///
/// // Or with the arms of a macro
/// map_on_file!("asset/logo.png", ($path:literal, $bytes:expr, $fs_meta:expr) => {
///     println!("{}: {} bytes, modified {:?}", $path, $bytes.len(), $fs_meta.modified());
/// });
/// ```
///
/// The bytes are a constant (`&'static [u8; N]`), the metadata is not.
/// The path is relative to the folder of the crate (its `Cargo.toml`), and is not resolved: it has its extension.
#[proc_macro]
pub fn map_on_file(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as MapOn);
    let path = absolute(&input.path);
    let result = match path.is_dir() {
        true => Err(syn::Error::new(input.path.span(), format!("`{}` is a directory: use `map_on_dir!`", path.display()))),
        false => input.expand(&[Embedded { path: input.path.value(), absolute: path }]),
    };
    result.unwrap_or_else(syn::Error::into_compile_error).into()
}

/// Calls a macro for every file of the directory, recursively, sorted by path:
/// `my_macro!("dir/sub/a.png", include_bytes!(...), IoMetadata::new(...))`.
///
/// The paths are the path of the directory, followed by the path of the file in it (`/` separated).
/// See [`map_on_file!`] for the macro.
///
/// ```ignore
/// macro_rules! texture {
///     ($path:literal, $bytes:expr, $fs_meta:expr) => {
///         println!("{}: {} bytes", $path, $fs_meta.len());
///     };
/// }
/// map_on_dir!("asset", texture); // asset/guard.png: 480 bytes, asset/rock.png: ...
/// ```
#[proc_macro]
pub fn map_on_dir(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as MapOn);
    let dir = absolute(&input.path);
    let mut files = Vec::new();
    let result = list_files(&dir, input.path.value().trim_end_matches(['/', '\\']), &mut files)
        .map_err(|error| syn::Error::new(input.path.span(), format!("can't read the directory `{}`: {error}", dir.display())))
        .and_then(|()| input.expand(&files));
    result.unwrap_or_else(syn::Error::into_compile_error).into()
}

/// Embed the file in the binary, and write it to the current file system (`Fs`). Returns an `IoResult`.
///
/// ```ignore
/// embbed_file!("asset/logo.png")?;                       // written at `asset/logo.png`
/// embbed_file!("asset/logo.png", "textures/logo.png")?;  // written at another path (any `AsRef<Path>` expression)
/// on_wasm!(embbed_file!("asset/logo.png").unwrap());     // only on the web, where `Fs` is in memory
/// ```
///
/// The first path is relative to the folder of the crate (its `Cargo.toml`). The second one is where it is written
/// in `Fs` (the first one by default). Not resolved: they have their extension.
/// The bytes are borrowed: an `FsMemory` (the `Fs` of the web) doesn't copy them.
///
/// A path of Windows, like `env!("CARGO_MANIFEST_DIR")` in a binary built on Windows, is the same path on every
/// platform: `D:\game\asset` is written at `/game/asset`, where the `FsMemory` of the web reads `D:\game\asset` back.
#[proc_macro]
pub fn embbed_file(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as FsWrite);
    let path = absolute(&input.path);
    if path.is_dir() {
        return syn::Error::new(input.path.span(), format!("`{}` is a directory: use `embbed_dir!`", path.display())).into_compile_error().into();
    }
    let io = io_crate();
    let at = input.at();
    let bytes = include_bytes(&path, input.path.span());
    quote! {
        #io::FileSystemWrite::write_bytes_at(&#io::Fs, #io::embedded_path(::core::convert::AsRef::<::std::path::Path>::as_ref(&#at)), ::std::borrow::Cow::Borrowed(&#bytes[..]))
    }
    .into()
}

/// Embed the files of the directory in the binary (recursively), and write them to the current file system (`Fs`),
/// in the same directory. Returns an `IoResult`: stops at the first error.
///
/// ```ignore
/// embbed_dir!("asset")?;                    // asset/guard.png, asset/sub/rock.png...
/// embbed_dir!("asset", "data/textures")?;   // data/textures/guard.png... (any `AsRef<Path>` expression)
/// on_wasm!(embbed_dir!("asset").unwrap());  // only on the web, where `Fs` is in memory
/// ```
///
/// See [`embbed_file!`] for the paths.
#[proc_macro]
pub fn embbed_dir(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as FsWrite);
    let dir = absolute(&input.path);
    if !dir.is_dir() {
        return syn::Error::new(input.path.span(), format!("`{}` is not a directory: use `embbed_file!`", dir.display())).into_compile_error().into();
    }
    let mut files = Vec::new();
    if let Err(error) = list_files(&dir, "", &mut files) {
        return syn::Error::new(input.path.span(), format!("can't read the directory `{}`: {error}", dir.display())).into_compile_error().into();
    }
    let io = io_crate();
    let at = input.at();
    let writes = files.iter().map(|file| {
        let relative = LitStr::new(file.path.trim_start_matches('/'), input.path.span());
        let bytes = include_bytes(&file.absolute, input.path.span());
        quote!(#io::FileSystemWrite::write_bytes_at(&#io::Fs, __hexga_dir.join(#relative), ::std::borrow::Cow::Borrowed(&#bytes[..]))?;)
    });
    quote! {
        (|| -> #io::IoResult {
            let __hexga_dir = #at;
            let __hexga_dir = #io::embedded_path(::core::convert::AsRef::<::std::path::Path>::as_ref(&__hexga_dir));
            #(#writes)*
            ::core::result::Result::Ok(())
        })()
    }
    .into()
}

/// A file to embed.
struct Embedded {
    /// As given to the macro, then `/` and its path in the directory.
    path: String,
    absolute: PathBuf,
}

/// `"path", my_macro`, `"path", my_macro, extra, args` or `"path", (arms) => { ... }`.
struct MapOn {
    path: LitStr,
    target: MapTarget,
}

enum MapTarget {
    /// The extra arguments, starting with their `,` (or empty).
    Macro { name: Ident, args: TokenStream2 },
    /// The arms of a `macro_rules!`.
    Arms(TokenStream2),
}

impl Parse for MapOn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let rest: TokenStream2 = input.parse()?;
        let mut tokens = rest.clone().into_iter();
        let target = match (tokens.next(), tokens.next()) {
            (None, _) => return Err(input.error("expected a macro, or the arms of a macro")),
            (Some(TokenTree::Ident(name)), None) => MapTarget::Macro { name, args: TokenStream2::new() },
            (Some(TokenTree::Ident(name)), Some(TokenTree::Punct(comma))) if comma.as_char() == ',' => {
                let args: TokenStream2 = rest.into_iter().skip(1).collect();
                // Only a trailing comma: no extra argument
                let args = match args.clone().into_iter().count() {
                    1 => TokenStream2::new(),
                    _ => args,
                };
                MapTarget::Macro { name, args }
            }
            _ => MapTarget::Arms(rest),
        };
        Ok(Self { path, target })
    }
}

impl MapOn {
    fn expand(&self, files: &[Embedded]) -> syn::Result<TokenStream2> {
        let io = io_crate();
        let mut calls = Vec::new();
        for file in files {
            let path = LitStr::new(&file.path, self.path.span());
            let bytes = include_bytes(&file.absolute, self.path.span());
            let metadata = metadata(&io, &file.absolute, self.path.span())?;
            calls.push((path, bytes, metadata));
        }
        Ok(match &self.target {
            MapTarget::Macro { name, args } => {
                let calls = calls.iter().map(|(path, bytes, metadata)| quote!(#name!(#path, #bytes, #metadata #args);));
                quote!(#(#calls)*)
            }
            MapTarget::Arms(arms) => {
                let calls = calls.iter().map(|(path, bytes, metadata)| quote!(__hexga_map_on_file!(#path, #bytes, #metadata);));
                quote! {
                    macro_rules! __hexga_map_on_file { #arms }
                    #(#calls)*
                }
            }
        })
    }
}

/// `"compile time path"` or `"compile time path", runtime_path_expression`.
struct FsWrite {
    path: LitStr,
    at: Option<Expr>,
}

impl Parse for FsWrite {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        let mut at = None;
        if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            at = Some(input.parse()?);
            input.parse::<Option<Token![,]>>()?;
        }
        Ok(Self { path, at })
    }
}

impl FsWrite {
    /// Where it is written in `Fs`: the compile time path by default.
    fn at(&self) -> TokenStream2 {
        match &self.at {
            Some(at) => quote!(#at),
            None => {
                let path = &self.path;
                quote!(#path)
            }
        }
    }
}

/// `include_bytes!("absolute path")`: a `&'static [u8; N]`.
fn include_bytes(path: &Path, span: Span) -> TokenStream2 {
    let absolute = LitStr::new(&path.to_string_lossy(), span);
    quote!(include_bytes!(#absolute))
}

/// The `IoMetadata` expression of the file: its size and times.
fn metadata(io: &TokenStream2, path: &Path, span: Span) -> syn::Result<TokenStream2> {
    let metadata = std::fs::metadata(path).map_err(|error| syn::Error::new(span, format!("can't read `{}`: {error}", path.display())))?;
    let len = Literal::u64_suffixed(metadata.len());
    let created = time(io, metadata.created());
    let modified = time(io, metadata.modified());
    let accessed = time(io, metadata.accessed());
    Ok(quote! {
        #io::IoMetadata::new(::core::option::Option::Some(#io::FileKind::File), #len)
            .with_created(#created)
            .with_modified(#modified)
            .with_accessed(#accessed)
    })
}

/// An `Option<hexga_io::SystemTime>` expression.
fn time(io: &TokenStream2, time: std::io::Result<SystemTime>) -> TokenStream2 {
    match time.ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()) {
        Some(since) => {
            let (secs, nanos) = (Literal::u64_suffixed(since.as_secs()), Literal::u32_suffixed(since.subsec_nanos()));
            quote!(#io::SystemTime::UNIX_EPOCH.checked_add(::core::time::Duration::new(#secs, #nanos)))
        }
        None => quote!(::core::option::Option::None),
    }
}

/// The files of the directory, recursively, sorted by path. `written`: the directory as given to the macro.
fn list_files(dir: &Path, written: &str, files: &mut Vec<Embedded>) -> std::io::Result<()> {
    for (name, absolute) in sorted_entries(dir)? {
        let path = format!("{written}/{}", name.to_string_lossy());
        match absolute.is_dir() {
            true => list_files(&absolute, &path, files)?,
            false => files.push(Embedded { path, absolute }),
        }
    }
    Ok(())
}

/// The content of the directory (name, absolute path), sorted by name: the same order on every platform.
fn sorted_entries(dir: &Path) -> std::io::Result<Vec<(std::ffi::OsString, PathBuf)>> {
    let mut entries = std::fs::read_dir(dir)?.map(|entry| entry.map(|entry| (entry.file_name(), entry.path()))).collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

/// Relative to the folder of the crate that calls the macro.
fn absolute(path: &LitStr) -> PathBuf {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from).unwrap_or_default();
    manifest_dir.join(path.value())
}

/// The path of `hexga_io`, from the crates of the caller: `hexga_io` itself, or a crate that re-exports it as `io`.
fn io_crate() -> TokenStream2 {
    for (name, io) in [("hexga_io", quote!()), ("hexga_asset", quote!(::io)), ("hexga", quote!(::io)), ("hexga_engine", quote!(::io))] {
        match crate_name(name) {
            Ok(FoundCrate::Name(found)) => {
                let found = Ident::new(&found, Span::call_site());
                return quote!(::#found #io);
            }
            // `Itself` is also returned for the examples and tests of the crate, where `crate` is the example
            Ok(FoundCrate::Itself) => {
                let name = Ident::new(name, Span::call_site());
                return quote!(::#name #io);
            }
            Err(_) => {}
        }
    }
    quote!(::hexga_io)
}
