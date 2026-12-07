//! Shipped files must not name a path that only exists on the author's machine.
//! The patterns are assembled from pieces so this file does not match itself.

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Lowercase patterns; lines are lowercased before matching, so `d:\dev` is caught too.
fn forbidden() -> Vec<String> {
    let dev = ["dev", "repos"];
    vec![
        format!("d:\\{}\\{}", dev[0], dev[1]),
        format!("d:\\\\{}\\\\{}", dev[0], dev[1]),
        format!("d:/{}/{}", dev[0], dev[1]),
        format!("c:\\users\\{}", "sandr"),
        format!("c:/users/{}", "sandr"),
    ]
}

fn collect(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if name == "target" || name.starts_with('.') {
                continue;
            }
            collect(&path, exts, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if exts.contains(&ext) {
                out.push(path);
            }
        }
    }
}

/// Fleet rule: no em dash in any file. It once turned into a literal escape string on write.
#[test]
fn text_files_have_no_em_dash() {
    let root = repo_root();
    let mut files = Vec::new();
    for (dir, exts) in [
        ("crates", &["rs", "toml", "urdf"][..]),
        ("docs", &["md", "html"][..]),
        ("web", &["html", "js"][..]),
        ("skills", &["md"][..]),
        (".github", &["md", "yml"][..]),
        ("scripts", &["ps1", "psd1", "py"][..]),
    ] {
        collect(&root.join(dir), exts, &mut files);
    }
    for top in [
        "README.md",
        "HELP.md",
        "CHANGELOG_LATEST.md",
        "CONTRIBUTING.md",
        "AGENTS.md",
    ] {
        files.push(root.join(top));
    }
    let mut hits = Vec::new();
    for file in &files {
        if let Ok(text) = std::fs::read_to_string(file) {
            for (number, line) in text.lines().enumerate() {
                if line.contains('\u{2014}') {
                    hits.push(format!("{}:{}", file.display(), number + 1));
                }
            }
        }
    }
    assert!(hits.is_empty(), "em dash found: {hits:?}");
}

#[test]
fn shipped_files_have_no_machine_paths() {
    let root = repo_root();
    let mut files = Vec::new();
    for (dir, exts) in [
        ("crates", &["rs", "toml"][..]),
        ("web", &["html", "js"][..]),
        ("docs/brochure", &["html"][..]),
        ("mcpb", &["json"][..]),
        ("installer", &["nsi"][..]),
        ("skills", &["md"][..]),
        ("docs", &["md", "html"][..]),
        ("assets", &["md", "py", "urdf", "json"][..]),
        (
            "simulation",
            &["md", "py", "xml", "cs", "html", "json", "godot"][..],
        ),
    ] {
        collect(&root.join(dir), exts, &mut files);
    }
    assert!(files.len() > 10, "scan found only {} files", files.len());
    let patterns = forbidden();
    let mut hits = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|p| lower.contains(p.as_str())) {
                hits.push(format!("{}:{}", file.display(), number + 1));
            }
        }
    }
    assert!(hits.is_empty(), "machine paths found: {hits:?}");
}
