//! Embeds the icon, the DPI manifest and the version resource. The updater compares
//! FileVersion x.y.z.0 with release tags, so it comes from the workspace version.

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let numbers: Vec<&str> = version.split(['.', '-']).take(3).collect();
    let comma = format!("{},0", numbers.join(","));
    let dotted = format!("{}.0", numbers.join("."));
    let escape = |path: &str| path.replace('\\', "\\\\");
    let icon = escape(&format!("{dir}\\..\\..\\..\\winbar.ico"));
    let manifest = escape(&format!("{dir}\\app.manifest"));
    let rc = format!(
        r#"1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {comma}
PRODUCTVERSION {comma}
FILEOS 0x40004
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "winBar"
      VALUE "FileVersion", "{dotted}"
      VALUE "ProductName", "winBar"
      VALUE "ProductVersion", "{dotted}"
      VALUE "OriginalFilename", "TaskbarTweaker.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let path = format!("{out}\\app.rc");
    if std::fs::write(&path, rc).is_ok() {
        embed_resource::compile(&path, embed_resource::NONE)
            .manifest_required()
            .ok();
    }
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=../../../winbar.ico");
}
