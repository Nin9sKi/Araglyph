use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/7arf.ico");
    println!("cargo:rerun-if-changed=data/lexicon.tsv");
    println!("cargo:rerun-if-changed=data/bigrams.tsv");
    println!("cargo:rerun-if-changed=src/bin/7arf.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let is_x86 = env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "x86";
    let gui_enabled = env::var_os("CARGO_FEATURE_GUI").is_some();
    let tool = if is_x86 {
        "i686-w64-mingw32-windres.exe"
    } else {
        "x86_64-w64-mingw32-windres.exe"
    };

    for (stem, description) in [
        ("sevenarf.dll", "7arf Text Service"),
        ("7arf-check.exe", "7arf Engine Verification"),
        ("7arf.exe", "7arf Settings"),
        ("profile-trial.exe", "7arf Profile Registration"),
        ("registered-probe.exe", "7arf Activation Test"),
    ] {
        let dll = stem.ends_with(".dll");
        if stem == "7arf.exe"
            && (is_x86 || !gui_enabled || !std::path::Path::new("src/bin/7arf.rs").exists())
        {
            continue;
        }
        let name = stem.split('.').next().unwrap();
        let script = out.join(format!("{name}.rc"));
        let obj = out.join(format!("{name}.o"));
        let path = std::env::current_dir()
            .unwrap()
            .join("assets/7arf.ico")
            .to_string_lossy()
            .replace('\\', "/");
        let kind = if dll { 2 } else { 1 };
        // Note: GPUI embeds its own RT_MANIFEST (ID 24) for 7arf.exe via gpui/windows-manifest.
        fs::write(
            &script,
            format!(
                r#"
1 ICON "{path}"
1 VERSIONINFO
FILEVERSION 0,2,0,0
PRODUCTVERSION 0,2,0,0
FILEOS 0x40004
FILETYPE {kind}
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "CompanyName", "I.Y. (Nin9sKi)"
   VALUE "FileDescription", "{description}"
   VALUE "ProductName", "7arf"
   VALUE "FileVersion", "0.2.0.0"
   VALUE "ProductVersion", "0.2.0"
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
