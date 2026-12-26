#![doc = include_str!("../README.md")]
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::quote;
use syn::{Expr, Ident, ItemFn, parse_macro_input};

/// Turns an `async fn` into the app main loop, macroquad style.
///
/// ```ignore
/// use hexga_engine::prelude::*;
///
/// #[hexga_engine::main]
/// async fn main() {
///     loop {
///         let frame = AppLoop.next_frame().await;
///         // update with `frame.dt`, read `frame.events`, draw with `Draw`...
///     }
/// }
/// ```
///
/// The function can return `()` or `Result<(), E>` where `E: Debug`.
/// Returning exits the app. An error is logged before exiting.
///
/// The app can be configured, macroquad style:
///
/// - `#[hexga_engine::main]`: the default `AppParam`.
/// - `#[hexga_engine::main("My app")]`: the window title.
/// - `#[hexga_engine::main(app_param)]`: a function `fn app_param() -> AppParam`.
/// - `#[hexga_engine::main(AppParam::default())]`: any `AppParam` expression.
///
/// On Android, it is also the entry point of the app (`android_main`).
///
/// The future is created once the window and the GPU are ready, then polled once per frame.
#[proc_macro_attribute]
pub fn main(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let param = if attr.is_empty() {
        None
    } else {
        Some(parse_macro_input!(attr as Expr))
    };

    if input.sig.asyncness.is_none() {
        return syn::Error::new_spanned(input.sig.fn_token, "`#[hexga_engine::main]` requires an `async fn`")
            .to_compile_error()
            .into();
    }
    if !input.sig.inputs.is_empty() {
        return syn::Error::new_spanned(&input.sig.inputs, "`#[hexga_engine::main]` takes no arguments")
            .to_compile_error()
            .into();
    }
    if !input.sig.generics.params.is_empty() {
        return syn::Error::new_spanned(&input.sig.generics, "`#[hexga_engine::main]` can't be generic")
            .to_compile_error()
            .into();
    }

    let engine = match crate_name("hexga_engine") {
        Ok(FoundCrate::Name(name)) => {
            let name = Ident::new(&name, proc_macro2::Span::call_site());
            quote!(::#name)
        }
        // `Itself` is also returned for the examples of `hexga_engine`, where `crate` is the example.
        Ok(FoundCrate::Itself) | Err(_) => quote!(::hexga_engine),
    };

    let attrs = &input.attrs;
    let vis = &input.vis;
    let name = &input.sig.ident;
    let output = &input.sig.output;
    let body = &input.block;
    let param = match param {
        Some(param) => quote!(#param),
        None => quote!(#engine::app::AppParam::default()),
    };

    quote! {
        #(#attrs)*
        #vis fn #name() -> #engine::app::AppResult {
            async fn __hexga_main() #output #body
            #engine::app::run_main(__hexga_main, #param)
        }

        // What Android calls to start the app: see `how_to_compile_for_android.md` in `hexga_engine`.
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        fn android_main(app: #engine::event_loop::android::AndroidApp) {
            #engine::event_loop::android::Android.init(app);
            let _ = #name();
            // The system keeps the process to open the app again, and an event loop is only made once in a process.
            ::std::process::exit(0);
        }
    }
    .into()
}
