use std::{env, fs, path::PathBuf};

include!("src/icon_art.rs");

const ICON_SIZES: [usize; 5] = [16, 24, 32, 48, 64];

fn bmp_entry(size: usize) -> Vec<u8> {
    let rgba = icon_rgba(size);
    let mask_stride = size.div_ceil(32) * 4;
    let mut data = Vec::new();
    data.extend_from_slice(&40u32.to_le_bytes());
    data.extend_from_slice(&(size as i32).to_le_bytes());
    data.extend_from_slice(&(size as i32 * 2).to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&32u16.to_le_bytes());
    data.extend_from_slice(&[0; 24]);
    for y in (0..size).rev() {
        for x in 0..size {
            let p = &rgba[(y * size + x) * 4..][..4];
            data.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    for y in (0..size).rev() {
        let mut row = vec![0u8; mask_stride];
        for x in 0..size {
            if rgba[(y * size + x) * 4 + 3] == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        data.extend_from_slice(&row);
    }
    data
}

fn ico_file() -> Vec<u8> {
    let entries: Vec<Vec<u8>> = ICON_SIZES.iter().map(|&s| bmp_entry(s)).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * entries.len();
    for (size, data) in ICON_SIZES.iter().zip(&entries) {
        out.extend_from_slice(&[*size as u8, *size as u8, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for data in entries {
        out.extend_from_slice(&data);
    }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out.join("phosphor84.ico"), ico_file()).expect("write icon");

    let version = env::var("CARGO_PKG_VERSION").expect("version");
    let mut parts: Vec<&str> = version.split('.').collect();
    parts.resize(4, "0");
    let numeric = parts.join(",");
    let rc = format!(
        r#"1 ICON "phosphor84.ico"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "hamshamb"
      VALUE "FileDescription", "PHOSPHOR '84"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "phosphor84"
      VALUE "LegalCopyright", "Copyright (c) 2026 hamshamb"
      VALUE "OriginalFilename", "phosphor84.exe"
      VALUE "ProductName", "PHOSPHOR '84"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let rc_path = out.join("phosphor84.rc");
    fs::write(&rc_path, rc).expect("write rc");
    if let Err(err) = embed_resource::compile(&rc_path, embed_resource::NONE).manifest_optional() {
        println!("cargo:warning=Windows resources not embedded: {err}");
    }
}
