//! Regenerates the committed Windows bindings: `cargo run -p gen` from `rust/`.
//! Filter files list every API each crate uses, so the generated files stay small.
fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    windows_bindgen::builder()
        .filter_file(format!("{root}/gen/tap.txt"))
        .implements([
            "Windows.Win32.IClassFactory",
            "Windows.Win32.IObjectWithSite",
            "Windows.Win32.IVisualTreeServiceCallback2",
        ])
        .compose("Windows.UI.Xaml.Media.AcrylicBrush")
        .modules()
        .output(format!("{root}/tap/src/bindings.rs"))
        .write();
    windows_bindgen::builder()
        .filter_file(format!("{root}/gen/app.txt"))
        .output(format!("{root}/app/src/bindings.rs"))
        .write();
}
