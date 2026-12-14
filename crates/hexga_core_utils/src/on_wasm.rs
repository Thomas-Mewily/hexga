/// The code is only compiled on the web (`wasm32-unknown-unknown`), as a statement: elsewhere, it is not even
/// compiled (ex: files embedded by the code are not in the binary).
///
/// ```
/// # use hexga_core_utils::on_wasm;
/// let mut web = false;
/// on_wasm!(web = true);
/// on_wasm!({
///     web = true;
/// });
/// assert_eq!(web, cfg!(all(target_arch = "wasm32", target_os = "unknown")));
/// ```
#[macro_export]
macro_rules! on_wasm {
    ($($code:tt)*) => {
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        {
            $($code)*;
        }
    };
}
