//! Links the program icon into strax.exe (docs/DESIGN.md, "Logo"). On
//! Windows it writes `assets/icon/strax.ico` as a compiled resource file
//! (.res), as the resource compiler does for `1 ICON "strax.ico"`, and
//! hands it to the linker. MSVC's link.exe and lld-link read .res files
//! themselves, so no resource compiler and no build dependency is needed
//! (docs/DEPENDENCIES.md). Builds for `windows-gnu` get no icon: GNU's ld
//! would need the resource as a COFF object made by windres. Elsewhere
//! the script does nothing.

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// The resource ID of the icon group; `app/window_icon.rs` loads it.
const ICON_ID: u16 = 1;
/// Resource types (winuser.h).
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
/// Memory flags as rc.exe writes them: moveable and discardable, the
/// group also pure. Windows ignores them, but they keep the file as rc
/// would write it.
const ICON_FLAGS: u16 = 0x1010;
const GROUP_FLAGS: u16 = 0x1030;
/// English (United States), rc's default language.
const LANGUAGE: u16 = 0x0409;

fn main() -> Result<(), Box<dyn Error>> {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("no CARGO_MANIFEST_DIR")?);
    let icon = manifest.join("../../assets/icon/strax.ico");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={}", icon.display());
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let ico = fs::read(&icon).map_err(|error| format!("{}: {error}", icon.display()))?;
    let res = PathBuf::from(env::var_os("OUT_DIR").ok_or("no OUT_DIR")?).join("strax.res");
    fs::write(&res, resource_file(&ico)?)?;
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo::rustc-link-arg-bins={}", res.display());
    }
    Ok(())
}

/// A .res file with every image of the .ico file `ico` as an icon
/// (IDs 1, 2, …) and the icon group `ICON_ID` that lists them.
fn resource_file(ico: &[u8]) -> Result<Vec<u8>, String> {
    let field = |offset: usize, len: usize| {
        ico.get(offset..offset + len)
            .ok_or_else(|| format!("strax.ico ends before byte {}", offset + len))
    };
    let number = |offset: usize, len: usize| -> Result<usize, String> {
        let bytes = field(offset, len)?;
        Ok(bytes
            .iter()
            .rev()
            .fold(0, |value, &byte| value << 8 | usize::from(byte)))
    };
    if number(0, 2)? != 0 || number(2, 2)? != 1 {
        return Err("strax.ico is not an icon file".into());
    }
    let count = number(4, 2)?;
    // A .res file starts with an empty entry.
    let mut res = entry(0, 0, 0, 0, &[]);
    let mut group = [0u16, 1, count as u16].map(u16::to_le_bytes).concat();
    for index in 0..count {
        let directory = 6 + 16 * index;
        let id = (index + 1) as u16;
        let image = field(number(directory + 12, 4)?, number(directory + 8, 4)?)?;
        res.extend(entry(RT_ICON, id, ICON_FLAGS, LANGUAGE, image));
        // The group's entry is the icon file's entry with the resource ID
        // in place of the file offset.
        group.extend(field(directory, 12)?);
        group.extend(id.to_le_bytes());
    }
    res.extend(entry(RT_GROUP_ICON, ICON_ID, GROUP_FLAGS, LANGUAGE, &group));
    Ok(res)
}

/// One resource: a 32-byte header with numeric type and name, then the
/// data, padded to four bytes.
fn entry(kind: u16, name: u16, flags: u16, language: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(32 + data.len() + 3);
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(32u32.to_le_bytes());
    for half in [0xFFFF, kind, 0xFFFF, name] {
        bytes.extend(half.to_le_bytes());
    }
    // Data version, then flags and language, then version and
    // characteristics.
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(flags.to_le_bytes());
    bytes.extend(language.to_le_bytes());
    bytes.extend([0; 8]);
    bytes.extend(data);
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes
}
