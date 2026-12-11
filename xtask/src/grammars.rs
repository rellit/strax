//! `cargo xtask build-grammars`: compiles the tree-sitter grammars Strax
//! ships to WebAssembly with clang and writes one folder per grammar, the
//! way strax-core's `Grammars` reads them:
//!
//! ```text
//! <out>/<id>/grammar.wasm     the parser, exporting tree_sitter_<name>
//!           /grammar.toml     exported symbol and Strax language
//!           /highlights.scm   highlight query
//!           /injections.scm   injection query, if the grammar has one
//!           /tags.scm         definitions for the function list, if any
//!           /LICENSE          the grammar's licence
//! ```
//!
//! The grammar crates and their exact versions are listed in
//! `grammars/Cargo.toml`; `cargo metadata` tells where Cargo keeps their
//! sources. The queries are composed like the compiled-in grammars of the
//! tests (`crates/strax-core/tests/support/native_grammars.rs`).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::wasm::{ALLOWED_IMPORTS, imports};
use crate::workspace_root;

/// A query file inside a grammar crate, or, for [`OWN`], in Strax's
/// `grammars/` folder.
struct QueryFile {
    krate: &'static str,
    path: &'static str,
}

const fn query(krate: &'static str, path: &'static str) -> QueryFile {
    QueryFile { krate, path }
}

/// One grammar Strax ships.
struct GrammarSpec {
    /// The folder name, as `Grammars` looks it up: the Strax language id,
    /// or the injection name for a grammar only used embedded.
    id: &'static str,
    /// The crate with the parser sources.
    krate: &'static str,
    /// The folder of `parser.c` (and `scanner.c`) inside the crate.
    source: &'static str,
    /// The language function the parser exports.
    symbol: &'static str,
    /// The Strax language whose text the grammar parses.
    language: &'static str,
    /// Joined in this order; a grammar extending another (C++ extends C)
    /// starts with the base's queries, as in its `tree-sitter.json`.
    highlights: &'static [QueryFile],
    /// Only where an embedded language matters for reading or typing.
    injections: &'static [QueryFile],
    /// The definitions for the function list; joined like `highlights`.
    tags: &'static [QueryFile],
}

const BASH: &str = "tree-sitter-bash";
const BATCH: &str = "tree-sitter-batch";
const C: &str = "tree-sitter-c";
const CMAKE: &str = "tree-sitter-cmake";
const CPP: &str = "tree-sitter-cpp";
const C_SHARP: &str = "tree-sitter-c-sharp";
const CSS: &str = "tree-sitter-css";
const DART: &str = "tree-sitter-dart";
const DIFF: &str = "tree-sitter-diff";
const ELIXIR: &str = "tree-sitter-elixir";
const GO: &str = "tree-sitter-go";
const HASKELL: &str = "tree-sitter-haskell";
const HTML: &str = "tree-sitter-html";
const INI: &str = "tree-sitter-ini";
const JAVA: &str = "tree-sitter-java";
const JAVASCRIPT: &str = "tree-sitter-javascript";
const JSON: &str = "tree-sitter-json";
const LUA: &str = "tree-sitter-lua";
const MAKE: &str = "tree-sitter-make";
const MARKDOWN: &str = "tree-sitter-md";
const PASCAL: &str = "tree-sitter-pascal";
const PHP: &str = "tree-sitter-php";
const POWERSHELL: &str = "tree-sitter-powershell";
const PYTHON: &str = "tree-sitter-python";
const R: &str = "tree-sitter-r";
const RUBY: &str = "tree-sitter-ruby";
const RUST: &str = "tree-sitter-rust";
const SQL: &str = "tree-sitter-sequel";
const SWIFT: &str = "tree-sitter-swift";
const ZIG: &str = "tree-sitter-zig";
const TOML: &str = "tree-sitter-toml-ng";
const TYPESCRIPT: &str = "tree-sitter-typescript";
const XML: &str = "tree-sitter-xml";
const YAML: &str = "tree-sitter-yaml";
/// Not a crate: Strax's own queries in `grammars/`, for grammars that ship
/// no tags query (MIT, like Strax).
const OWN: &str = "strax";
const TAGS: &str = "queries/tags.scm";

const HIGHLIGHTS: &str = "queries/highlights.scm";

/// A grammar whose sources and queries sit in the crate's usual places.
const fn plain(
    id: &'static str,
    krate: &'static str,
    symbol: &'static str,
    language: &'static str,
    highlights: &'static [QueryFile],
) -> GrammarSpec {
    GrammarSpec {
        id,
        krate,
        source: "src",
        symbol,
        language,
        highlights,
        injections: &[],
        tags: &[],
    }
}

const GRAMMARS: &[GrammarSpec] = &[
    GrammarSpec {
        tags: &[query(OWN, "queries/shell/tags.scm")],
        ..plain(
            "shell",
            BASH,
            "tree_sitter_bash",
            "shell",
            &[query(BASH, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(C, TAGS)],
        ..plain("c", C, "tree_sitter_c", "c", &[query(C, HIGHLIGHTS)])
    },
    GrammarSpec {
        tags: &[query(CPP, TAGS)],
        ..plain(
            "cpp",
            CPP,
            "tree_sitter_cpp",
            "cpp",
            &[query(C, HIGHLIGHTS), query(CPP, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(C_SHARP, TAGS)],
        ..plain(
            "csharp",
            C_SHARP,
            "tree_sitter_c_sharp",
            "csharp",
            &[query(C_SHARP, HIGHLIGHTS)],
        )
    },
    plain(
        "css",
        CSS,
        "tree_sitter_css",
        "css",
        &[query(CSS, HIGHLIGHTS)],
    ),
    GrammarSpec {
        tags: &[query(GO, TAGS)],
        ..plain("go", GO, "tree_sitter_go", "go", &[query(GO, HIGHLIGHTS)])
    },
    GrammarSpec {
        injections: &[query(HTML, "queries/injections.scm")],
        ..plain(
            "html",
            HTML,
            "tree_sitter_html",
            "html",
            &[query(HTML, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(JAVA, TAGS)],
        ..plain(
            "java",
            JAVA,
            "tree_sitter_java",
            "java",
            &[query(JAVA, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(JAVASCRIPT, TAGS)],
        ..plain(
            "javascript",
            JAVASCRIPT,
            "tree_sitter_javascript",
            "javascript",
            &[
                query(JAVASCRIPT, HIGHLIGHTS),
                query(JAVASCRIPT, "queries/highlights-jsx.scm"),
            ],
        )
    },
    plain(
        "json",
        JSON,
        "tree_sitter_json",
        "json",
        &[query(JSON, HIGHLIGHTS)],
    ),
    GrammarSpec {
        id: "markdown",
        krate: MARKDOWN,
        source: "tree-sitter-markdown/src",
        symbol: "tree_sitter_markdown",
        language: "markdown",
        highlights: &[query(
            MARKDOWN,
            "tree-sitter-markdown/queries/highlights.scm",
        )],
        injections: &[query(
            MARKDOWN,
            "tree-sitter-markdown/queries/injections.scm",
        )],
        tags: &[query(OWN, "queries/markdown/tags.scm")],
    },
    GrammarSpec {
        id: "markdown_inline",
        krate: MARKDOWN,
        source: "tree-sitter-markdown-inline/src",
        symbol: "tree_sitter_markdown_inline",
        language: "markdown",
        highlights: &[query(
            MARKDOWN,
            "tree-sitter-markdown-inline/queries/highlights.scm",
        )],
        injections: &[query(
            MARKDOWN,
            "tree-sitter-markdown-inline/queries/injections.scm",
        )],
        tags: &[],
    },
    GrammarSpec {
        id: "php",
        krate: PHP,
        source: "php/src",
        symbol: "tree_sitter_php",
        language: "php",
        highlights: &[query(PHP, HIGHLIGHTS)],
        // The crate ships injections-text.scm (HTML around the PHP code)
        // without exporting it; read from the source here.
        injections: &[
            query(PHP, "queries/injections.scm"),
            query(PHP, "queries/injections-text.scm"),
        ],
        tags: &[query(PHP, TAGS)],
    },
    GrammarSpec {
        tags: &[query(PYTHON, TAGS)],
        ..plain(
            "python",
            PYTHON,
            "tree_sitter_python",
            "python",
            &[query(PYTHON, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(RUBY, TAGS)],
        ..plain(
            "ruby",
            RUBY,
            "tree_sitter_ruby",
            "ruby",
            &[query(RUBY, HIGHLIGHTS)],
        )
    },
    GrammarSpec {
        tags: &[query(RUST, TAGS), query(OWN, "queries/rust/tags.scm")],
        ..plain(
            "rust",
            RUST,
            "tree_sitter_rust",
            "rust",
            &[query(RUST, HIGHLIGHTS)],
        )
    },
    plain(
        "sql",
        SQL,
        "tree_sitter_sql",
        "sql",
        &[query(SQL, HIGHLIGHTS)],
    ),
    plain(
        "toml",
        TOML,
        "tree_sitter_toml",
        "toml",
        &[query(TOML, HIGHLIGHTS)],
    ),
    GrammarSpec {
        id: "typescript",
        krate: TYPESCRIPT,
        source: "typescript/src",
        symbol: "tree_sitter_typescript",
        language: "typescript",
        highlights: &[query(JAVASCRIPT, HIGHLIGHTS), query(TYPESCRIPT, HIGHLIGHTS)],
        injections: &[],
        tags: &[query(JAVASCRIPT, TAGS), query(TYPESCRIPT, TAGS)],
    },
    GrammarSpec {
        id: "tsx",
        krate: TYPESCRIPT,
        source: "tsx/src",
        symbol: "tree_sitter_tsx",
        language: "tsx",
        highlights: &[
            query(JAVASCRIPT, HIGHLIGHTS),
            query(JAVASCRIPT, "queries/highlights-jsx.scm"),
            query(TYPESCRIPT, HIGHLIGHTS),
        ],
        injections: &[],
        tags: &[query(JAVASCRIPT, TAGS), query(TYPESCRIPT, TAGS)],
    },
    GrammarSpec {
        id: "xml",
        krate: XML,
        source: "xml/src",
        symbol: "tree_sitter_xml",
        language: "xml",
        highlights: &[query(XML, "queries/xml/highlights.scm")],
        injections: &[],
        tags: &[],
    },
    plain(
        "yaml",
        YAML,
        "tree_sitter_yaml",
        "yaml",
        &[query(YAML, HIGHLIGHTS)],
    ),
    // GOAL.md, M32: more languages, each with the crate's own queries.
    plain(
        "batch",
        BATCH,
        "tree_sitter_batch",
        "batch",
        &[query(BATCH, HIGHLIGHTS)],
    ),
    plain(
        "cmake",
        CMAKE,
        "tree_sitter_cmake",
        "cmake",
        &[query(CMAKE, HIGHLIGHTS)],
    ),
    GrammarSpec {
        tags: &[query(DART, TAGS)],
        ..plain(
            "dart",
            DART,
            "tree_sitter_dart",
            "dart",
            &[query(DART, HIGHLIGHTS)],
        )
    },
    plain(
        "diff",
        DIFF,
        "tree_sitter_diff",
        "diff",
        &[query(DIFF, HIGHLIGHTS)],
    ),
    GrammarSpec {
        tags: &[query(ELIXIR, TAGS)],
        ..plain(
            "elixir",
            ELIXIR,
            "tree_sitter_elixir",
            "elixir",
            &[query(ELIXIR, HIGHLIGHTS)],
        )
    },
    plain(
        "haskell",
        HASKELL,
        "tree_sitter_haskell",
        "haskell",
        &[query(HASKELL, HIGHLIGHTS)],
    ),
    plain(
        "ini",
        INI,
        "tree_sitter_ini",
        "ini",
        &[query(INI, HIGHLIGHTS)],
    ),
    GrammarSpec {
        tags: &[query(LUA, TAGS)],
        ..plain(
            "lua",
            LUA,
            "tree_sitter_lua",
            "lua",
            &[query(LUA, HIGHLIGHTS)],
        )
    },
    plain(
        "makefile",
        MAKE,
        "tree_sitter_make",
        "makefile",
        &[query(MAKE, HIGHLIGHTS)],
    ),
    plain(
        "pascal",
        PASCAL,
        "tree_sitter_pascal",
        "pascal",
        &[query(PASCAL, HIGHLIGHTS)],
    ),
    plain(
        "powershell",
        POWERSHELL,
        "tree_sitter_powershell",
        "powershell",
        &[query(POWERSHELL, HIGHLIGHTS)],
    ),
    GrammarSpec {
        tags: &[query(R, TAGS)],
        ..plain("r", R, "tree_sitter_r", "r", &[query(R, HIGHLIGHTS)])
    },
    GrammarSpec {
        tags: &[query(SWIFT, TAGS)],
        ..plain(
            "swift",
            SWIFT,
            "tree_sitter_swift",
            "swift",
            &[query(SWIFT, HIGHLIGHTS)],
        )
    },
    plain(
        "zig",
        ZIG,
        "tree_sitter_zig",
        "zig",
        &[query(ZIG, HIGHLIGHTS)],
    ),
];

/// Licence files a crate may ship, in order of preference.
const LICENSE_FILES: &[&str] = &["LICENSE", "LICENSE-MIT", "LICENSE.md", "LICENSE.txt"];

/// The MIT licence text, for crates whose manifest says MIT but which ship
/// no licence file.
const MIT_TEXT: &str = "\
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the \"Software\"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
";

const HINT: &str = "build-grammars needs clang with the wasm32 target and wasm-ld \
(Debian/Ubuntu: apt-get install clang lld; Arch: pacman -S clang lld; \
macOS: brew install llvm lld; Windows: winget install LLVM.LLVM)";

struct Options {
    out: PathBuf,
    only: Option<Vec<String>>,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        out: workspace_root().join("target").join("grammars"),
        only: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--out" => options.out = PathBuf::from(value()?),
            "--only" => {
                let ids: Vec<String> = value()?.split(',').map(str::to_string).collect();
                if let Some(unknown) = ids
                    .iter()
                    .find(|id| GRAMMARS.iter().all(|grammar| grammar.id != id.as_str()))
                {
                    return Err(format!("no grammar \"{unknown}\""));
                }
                options.only = Some(ids);
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

/// A crate as `cargo metadata` describes it.
struct Package {
    version: String,
    root: PathBuf,
    license: String,
    authors: Vec<String>,
    repository: String,
}

pub fn build_grammars(args: &[String]) -> Result<(), String> {
    let options = parse(args)?;
    let start = Instant::now();
    fs::create_dir_all(&options.out).map_err(|error| io(&options.out, &error))?;
    check_clang(&options.out)?;
    let packages = packages()?;
    let include = workspace_root().join("xtask").join("wasm-include");
    let selected: Vec<&GrammarSpec> = GRAMMARS
        .iter()
        .filter(|grammar| {
            options
                .only
                .as_ref()
                .is_none_or(|ids| ids.iter().any(|id| id == grammar.id))
        })
        .collect();
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads.min(selected.len()) {
            scope.spawn(|| {
                while let Some(grammar) = selected.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = build_one(grammar, &packages, &include, &options.out);
                    match result {
                        Ok(line) => println!("{line}"),
                        Err(message) => failures
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .push(format!("{}: {message}", grammar.id)),
                    }
                }
            });
        }
    });
    let failures = failures
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    println!(
        "{} grammars in {} ({:.1} s)",
        selected.len(),
        options.out.display(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Compiles a two-line module to see that clang can target wasm32 and find
/// wasm-ld, so a missing tool shows as one clear message.
fn check_clang(out: &Path) -> Result<(), String> {
    let source = out.join("probe.c");
    let module = out.join("probe.wasm");
    fs::write(&source, "int strax_probe(void) { return 1; }\n")
        .map_err(|error| io(&source, &error))?;
    let result = clang(&[
        "--target=wasm32-unknown-unknown",
        "-fPIC",
        "-shared",
        "-nostdlib",
        "-Wl,--no-entry",
        "-Wl,--export=strax_probe",
        "-o",
        &module.to_string_lossy(),
        &source.to_string_lossy(),
    ]);
    let _ = fs::remove_file(&source);
    let _ = fs::remove_file(&module);
    result.map_err(|message| format!("{message}\n{HINT}"))
}

/// Runs clang; the error is clang's own message.
fn clang(args: &[&str]) -> Result<(), String> {
    let output = Command::new("clang")
        .args(args)
        .output()
        .map_err(|error| format!("cannot run clang: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "clang failed:\n{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// The grammar crates of `grammars/Cargo.toml`, by name.
fn packages() -> Result<HashMap<String, Package>, String> {
    let manifest = workspace_root().join("grammars").join("Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cargo metadata: {error}"))?;
    let text =
        |value: &serde_json::Value, key: &str| value[key].as_str().unwrap_or_default().to_string();
    let mut packages = HashMap::new();
    for package in metadata["packages"].as_array().into_iter().flatten() {
        let manifest_path = PathBuf::from(text(package, "manifest_path"));
        let Some(root) = manifest_path.parent() else {
            continue;
        };
        let authors = package["authors"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|author| author.as_str().map(str::to_string))
            .collect();
        packages.insert(
            text(package, "name"),
            Package {
                version: text(package, "version"),
                root: root.to_path_buf(),
                license: text(package, "license"),
                authors,
                repository: text(package, "repository"),
            },
        );
    }
    Ok(packages)
}

fn package<'a>(packages: &'a HashMap<String, Package>, name: &str) -> Result<&'a Package, String> {
    packages
        .get(name)
        .ok_or_else(|| format!("{name} is not in grammars/Cargo.toml"))
}

/// Builds one grammar folder; returns the line to print.
fn build_one(
    grammar: &GrammarSpec,
    packages: &HashMap<String, Package>,
    include: &Path,
    out: &Path,
) -> Result<String, String> {
    let start = Instant::now();
    let package = package(packages, grammar.krate)?;
    let dir = out.join(grammar.id);
    fs::create_dir_all(&dir).map_err(|error| io(&dir, &error))?;
    let module = dir.join("grammar.wasm");
    compile(
        grammar,
        &package.root.join(grammar.source),
        include,
        &module,
    )?;
    check_imports(&module)?;
    write_query(&dir.join("highlights.scm"), grammar.highlights, packages)?;
    write_optional_query(&dir.join("injections.scm"), grammar.injections, packages)?;
    write_optional_query(&dir.join("tags.scm"), grammar.tags, packages)?;
    write(&dir.join("grammar.toml"), &manifest(grammar, package))?;
    write(&dir.join("LICENSE"), &license(grammar.krate, package)?)?;
    let size = fs::metadata(&module).map_or(0, |metadata| metadata.len());
    Ok(format!(
        "{:<16} {:>11} bytes  {:>5.1} s  {} {}",
        grammar.id,
        size,
        start.elapsed().as_secs_f64(),
        grammar.krate,
        package.version
    ))
}

/// Compiles `parser.c` and `scanner.c` (if there is one) into a
/// WebAssembly side module, as tree-sitter's Wasm loader expects: position
/// independent, without a C library, exporting only the language function.
/// Calls into the C library stay imports; `check_imports` vets them.
fn compile(
    grammar: &GrammarSpec,
    source: &Path,
    include: &Path,
    module: &Path,
) -> Result<(), String> {
    let mut files = vec![source.join("parser.c")];
    let scanner = source.join("scanner.c");
    if scanner.exists() {
        files.push(scanner);
    }
    let export = format!("-Wl,--export={}", grammar.symbol);
    let include = format!("-I{}", include.display());
    let source_include = format!("-I{}", source.display());
    let module = module.to_string_lossy();
    let mut args = vec![
        "--target=wasm32-unknown-unknown",
        "-O2",
        "-fPIC",
        "-shared",
        "-nostdlib",
        "-fno-exceptions",
        "-fvisibility=hidden",
        &include,
        &source_include,
        &export,
        "-Wl,--allow-undefined",
        "-Wl,--no-entry",
        "-Wl,--strip-all",
        "-o",
        &module,
    ];
    let files: Vec<String> = files
        .iter()
        .map(|file| file.to_string_lossy().into_owned())
        .collect();
    args.extend(files.iter().map(String::as_str));
    clang(&args)
}

/// Fails if the module imports something tree-sitter's runtime does not
/// provide: the grammar would compile but never load.
fn check_imports(module: &Path) -> Result<(), String> {
    let bytes = fs::read(module).map_err(|error| io(module, &error))?;
    let imports = imports(&bytes).map_err(|message| format!("{}: {message}", module.display()))?;
    let unknown: Vec<String> = imports
        .into_iter()
        .map(|(_, name)| name)
        .filter(|name| !ALLOWED_IMPORTS.contains(&name.as_str()))
        .collect();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the parser needs {}, which tree-sitter's Wasm runtime does not provide; \
             add it to xtask/wasm-include",
            unknown.join(", ")
        ))
    }
}

/// Joins query files like the compiled-in grammars of the tests do.
/// Writes a query a grammar may not have; removes the file of an earlier
/// build if it has none.
fn write_optional_query(
    path: &Path,
    files: &[QueryFile],
    packages: &HashMap<String, Package>,
) -> Result<(), String> {
    if !files.is_empty() {
        return write_query(path, files, packages);
    }
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(io(path, &error)),
        _ => Ok(()),
    }
}

fn write_query(
    path: &Path,
    files: &[QueryFile],
    packages: &HashMap<String, Package>,
) -> Result<(), String> {
    let mut parts = Vec::new();
    for file in files {
        let source = if file.krate == OWN {
            workspace_root().join("grammars").join(file.path)
        } else {
            package(packages, file.krate)?.root.join(file.path)
        };
        parts.push(fs::read_to_string(&source).map_err(|error| io(&source, &error))?);
    }
    write(path, &parts.join("\n"))
}

fn manifest(grammar: &GrammarSpec, package: &Package) -> String {
    format!(
        "# Built by `cargo xtask build-grammars` from {} {}.\n\
         \n\
         # The function grammar.wasm exports that returns the tree-sitter language.\n\
         symbol = \"{}\"\n\
         \n\
         [language]\n\
         # The Strax language whose text the grammar parses (Language::id).\n\
         id = \"{}\"\n",
        grammar.krate, package.version, grammar.symbol, grammar.language
    )
}

/// The crate's licence file, or, if it ships none, the MIT text with the
/// authors from its manifest.
fn license(name: &str, package: &Package) -> Result<String, String> {
    for file in LICENSE_FILES {
        let path = package.root.join(file);
        if path.is_file() {
            return fs::read_to_string(&path).map_err(|error| io(&path, &error));
        }
    }
    if package.license != "MIT" {
        return Err(format!(
            "{name} {} ships no licence file and is not MIT ({}); add its licence by hand",
            package.version, package.license
        ));
    }
    let mut text = String::new();
    let _ = writeln!(
        text,
        "{name} {} is licensed under the MIT licence (its Cargo.toml).\n\
         The published crate contains no licence file; this is the MIT licence\n\
         text with the authors from the manifest.\n\
         Source: {}\n\n\
         MIT License\n\n\
         Copyright (c) {}\n",
        package.version,
        package.repository,
        package.authors.join(", ")
    );
    text += MIT_TEXT;
    Ok(text)
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| io(path, &error))
}

fn io(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}
