//! `cargo xtask licenses`: writes the components and license texts the
//! About dialog shows (`strax_app::about`), from what cargo-about finds for
//! the program. `--check` only compares, for CI.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::process::Command;

use serde_json::Value;

use crate::workspace_root;

const EMBEDDED: &str = "crates/strax-app/assets/licenses.txt";
const HINT: &str = "licenses needs cargo-about: cargo install cargo-about@0.9.3";

pub fn licenses(args: &[String]) -> Result<(), String> {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => return Err("licenses takes only --check".into()),
    };
    let list = list(&about()?)?;
    let file = workspace_root().join(EMBEDDED);
    if check {
        let current = fs::read_to_string(&file).unwrap_or_default();
        if current.replace("\r\n", "\n") != list {
            return Err(format!(
                "{EMBEDDED} is out of date: run `cargo xtask licenses`"
            ));
        }
        println!("{EMBEDDED} is up to date");
        return Ok(());
    }
    fs::write(&file, &list).map_err(|error| format!("{}: {error}", file.display()))?;
    println!("{EMBEDDED}: {} bytes", list.len());
    Ok(())
}

/// What cargo-about reports for the program, without the development
/// tools. Offline, so that the answer does not depend on a web service.
fn about() -> Result<Value, String> {
    let output = Command::new(env!("CARGO"))
        .args(["about", "generate", "--locked", "--offline", "--fail"])
        .args(["--format", "json", "--manifest-path"])
        .arg("crates/strax-app/Cargo.toml")
        .current_dir(workspace_root())
        .output()
        .map_err(|error| format!("cannot run cargo about: {error}. {HINT}"))?;
    if !output.status.success() {
        let errors = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo about failed. {HINT}\n{errors}"));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo about: {error}"))
}

/// The list in the format `strax_app::about::Components::parse` reads.
fn list(about: &Value) -> Result<String, String> {
    let licenses = about["licenses"]
        .as_array()
        .ok_or("cargo about reported no licenses")?;
    let field = |value: &Value, name: &str| {
        let text = value[name].as_str().unwrap_or_default();
        text.replace(['\t', '\n', '\r'], " ")
    };
    // Sorted by text and by component, so the file only changes when they do.
    let mut texts: BTreeMap<(String, &str), (String, Vec<String>)> = BTreeMap::new();
    for license in licenses {
        let text = license["text"].as_str().unwrap_or_default().trim_end();
        let entry = texts
            .entry((field(license, "id"), text))
            .or_insert_with(|| (field(license, "name"), Vec::new()));
        for user in license["used_by"].as_array().into_iter().flatten() {
            let component = &user["crate"];
            let name = field(component, "name");
            if name.starts_with("strax-") {
                continue;
            }
            entry.1.push(format!(
                "{name}\t{}\t{}\t{}",
                field(component, "version"),
                field(component, "license"),
                field(component, "repository"),
            ));
        }
    }
    texts.retain(|_, (_, users)| !users.is_empty());
    let mut components: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (at, (_, users)) in texts.values().enumerate() {
        for user in users {
            let places = components.entry(user).or_default();
            let place = at.to_string();
            if !places.contains(&place) {
                places.push(place);
            }
        }
    }
    let mut out = String::from("# Written by `cargo xtask licenses`; do not edit.\n");
    for (component, places) in &components {
        let _ = writeln!(out, "@crate\t{component}\t{}", places.join(","));
    }
    for ((id, text), (name, _)) in &texts {
        let _ = writeln!(out, "@text\t{id}\t{name}\t{}", text.lines().count());
        for line in text.lines() {
            let _ = writeln!(out, "{}", line.trim_end());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn shared_texts_are_written_once_and_own_crates_left_out() {
        let user = |name: &str| {
            json!({"crate": {
                "name": name, "version": "1.0.0", "license": "MIT", "repository": null
            }})
        };
        let about = json!({"licenses": [
            {"id": "MIT", "name": "MIT License", "text": "same\ntext\n",
             "used_by": [user("b"), user("strax-core")]},
            {"id": "MIT", "name": "MIT License", "text": "same\ntext",
             "used_by": [user("a")]},
        ]});
        assert_eq!(
            list(&about).expect("a list"),
            "# Written by `cargo xtask licenses`; do not edit.\n\
             @crate\ta\t1.0.0\tMIT\t\t0\n\
             @crate\tb\t1.0.0\tMIT\t\t0\n\
             @text\tMIT\tMIT License\t2\nsame\ntext\n"
        );
    }
}
