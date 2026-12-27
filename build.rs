use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/araglyph.ico");
    println!("cargo:rerun-if-changed=data/lexicon.tsv");
    println!("cargo:rerun-if-changed=data/bigrams.tsv");
    println!("cargo:rerun-if-changed=data/arabic-frequency.tsv");
    let version = env!("CARGO_PKG_VERSION");
    let version_numbers = version.replace('.', ",");
    println!("cargo:rerun-if-changed=src/bin/araglyph.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let is_x86 = env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "x86";
    let gui_enabled = env::var_os("CARGO_FEATURE_GUI").is_some();
    let tool = if is_x86 {
        "i686-w64-mingw32-windres.exe"
    } else {
        "x86_64-w64-mingw32-windres.exe"
    };

    for (stem, description) in [
        ("araglyph.dll", "Araglyph Text Service"),
        ("araglyph-check.exe", "Araglyph Engine Verification"),
        (
            "Araglyph.exe",
            "Araglyph — Native Franco Arabic Transliteration",
        ),
        ("araglyph-helper.exe", "Araglyph Setup Helper"),
        ("araglyph-probe.exe", "Araglyph Activation Check"),
    ] {
        let dll = stem.ends_with(".dll");
        if stem == "Araglyph.exe"
            && (is_x86 || !gui_enabled || !std::path::Path::new("src/bin/araglyph.rs").exists())
        {
            continue;
        }
        let name = stem.split('.').next().unwrap();
        let script = out.join(format!("{name}.rc"));
        let obj = out.join(format!("{name}.o"));
        let path = std::env::current_dir()
            .unwrap()
            .join("assets/araglyph.ico")
            .to_string_lossy()
            .replace('\\', "/");
        let kind = if dll { 2 } else { 1 };
        // Note: GPUI embeds its own RT_MANIFEST (ID 24) for Araglyph.exe via gpui/windows-manifest.
        fs::write(
            &script,
            format!(
                r#"
1 ICON "{path}"
1 VERSIONINFO
FILEVERSION {version_numbers},0
PRODUCTVERSION {version_numbers},0
FILEOS 0x40004
FILETYPE {kind}
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "CompanyName", "I.Y. (Nin9sKi)"
   VALUE "FileDescription", "{description}"
   VALUE "ProductName", "Araglyph"
   VALUE "FileVersion", "{version}.0"
   VALUE "ProductVersion", "{version}"
   VALUE "OriginalFilename", "{stem}"
   VALUE "LegalCopyright", "Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved."
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
            ),
        )
        .unwrap();
        assert!(
            Command::new(tool)
                .arg(&script)
                .arg("-o")
                .arg(&obj)
                .status()
                .unwrap()
                .success()
        );
        if dll {
            println!("cargo:rustc-link-arg-cdylib={}", obj.display())
        } else {
            println!("cargo:rustc-link-arg-bin={name}={}", obj.display())
        }
    }
}
