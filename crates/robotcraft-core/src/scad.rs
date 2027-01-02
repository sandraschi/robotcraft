//! OpenSCAD + BOSL2 parametric CAD engine for RobotCraft.
//!
//! Probes local OpenSCAD CLI and BOSL2 library installations, discovers parametric
//! `.scad` parts under `assets/`, parses top-level Customizer parameters, validates
//! `.scad` sources via CSG export, and renders STL/3MF/DXF/SVG/PNG outputs behind
//! an explicit `confirm` gate.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::time::Instant;

/// Supported OpenSCAD export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScadFormat {
    Stl,
    #[serde(rename = "3mf")]
    ThreeMf,
    Dxf,
    Svg,
    Png,
    Off,
    Csg,
}

impl ScadFormat {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "stl" => Ok(Self::Stl),
            "3mf" | "threemf" => Ok(Self::ThreeMf),
            "dxf" => Ok(Self::Dxf),
            "svg" => Ok(Self::Svg),
            "png" => Ok(Self::Png),
            "off" => Ok(Self::Off),
            "csg" => Ok(Self::Csg),
            other => Err(format!(
                "unsupported OpenSCAD format '{other}'; expected one of: stl, 3mf, dxf, svg, png, off, csg"
            )),
        }
    }

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Stl => "stl",
            Self::ThreeMf => "3mf",
            Self::Dxf => "dxf",
            Self::Svg => "svg",
            Self::Png => "png",
            Self::Off => "off",
            Self::Csg => "csg",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bosl2Info {
    pub found: bool,
    pub path: Option<String>,
    pub library_root: Option<String>,
    pub version_hint: Option<String>,
    pub modules_present: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScadToolchain {
    pub openscad_found: bool,
    pub openscad_path: Option<String>,
    pub openscad_version: Option<String>,
    pub bosl2: Bosl2Info,
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScadParam {
    pub name: String,
    pub default_value: String,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScadPartInfo {
    pub name: String,
    pub robot_id: String,
    pub rel_path: String,
    pub uses_bosl2: bool,
    pub bosl2_includes: Vec<String>,
    pub description: Option<String>,
    pub params: Vec<ScadParam>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedScadRender {
    pub program: String,
    pub args: Vec<String>,
    pub source_path: String,
    pub output_path: String,
    pub format: String,
    pub openscadpath: Option<String>,
}

/// Resolve the repository/asset workspace root.
///
/// Prefers `ROBOTCRAFT_REPO_ROOT` if set, then walks up from current_dir and
/// current_exe looking for an `assets/` folder containing robot packs.
#[must_use]
pub fn workspace_root() -> PathBuf {
    if let Ok(env_root) = std::env::var("ROBOTCRAFT_REPO_ROOT") {
        let trimmed = env_root.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.is_dir() {
                return p;
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            if ancestor.join("assets").join("saschibot").is_dir() {
                return ancestor.to_path_buf();
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor.join("assets").join("saschibot").is_dir() {
                return ancestor.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Locate the OpenSCAD CLI binary (`openscad.com` preferred on Windows for clean stdio).
#[must_use]
pub fn locate_openscad() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("OPENSCAD_PATH") {
        let p = PathBuf::from(custom.trim());
        if p.is_file() {
            return Some(p);
        }
    }

    let names: &[&str] = if cfg!(windows) {
        &["openscad.com", "openscad.exe", "openscad"]
    } else {
        &["openscad"]
    };

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    let mut candidates = Vec::new();
    if cfg!(windows) {
        for env_key in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(env_key) {
                let base_path = PathBuf::from(base);
                for folder in ["OpenSCAD", "OpenSCAD (Nightly)"] {
                    candidates.push(base_path.join(folder).join("openscad.com"));
                    candidates.push(base_path.join(folder).join("openscad.exe"));
                }
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let base_path = PathBuf::from(local).join("Programs").join("OpenSCAD");
            candidates.push(base_path.join("openscad.com"));
            candidates.push(base_path.join("openscad.exe"));
        }
    } else if cfg!(target_os = "macos") {
        candidates.push(PathBuf::from(
            "/Applications/OpenSCAD.app/Contents/MacOS/OpenSCAD",
        ));
    } else {
        candidates.push(PathBuf::from("/usr/bin/openscad"));
        candidates.push(PathBuf::from("/usr/local/bin/openscad"));
        candidates.push(PathBuf::from("/snap/bin/openscad"));
    }

    candidates.into_iter().find(|p| p.is_file())
}

/// Run `openscad --version` and return the first non-empty line.
#[must_use]
pub fn probe_openscad_version(bin: &Path) -> Option<String> {
    let output = ProcessCommand::new(bin).arg("--version").output().ok()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    combined
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// Locate a BOSL2 library directory containing `std.scad`.
#[must_use]
pub fn locate_bosl2(repo_root: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(custom) = std::env::var("BOSL2_PATH") {
        let p = PathBuf::from(custom.trim());
        candidates.push(p.clone());
        candidates.push(p.join("BOSL2"));
    }

    if let Some(scad_path) = std::env::var_os("OPENSCADPATH") {
        for dir in std::env::split_paths(&scad_path) {
            candidates.push(dir.join("BOSL2"));
            candidates.push(dir);
        }
    }

    if let Some(user_dirs) = directories::UserDirs::new() {
        if let Some(docs) = user_dirs.document_dir() {
            candidates.push(docs.join("OpenSCAD").join("libraries").join("BOSL2"));
        }
        let home = user_dirs.home_dir();
        candidates.push(
            home.join("Documents")
                .join("OpenSCAD")
                .join("libraries")
                .join("BOSL2"),
        );
        candidates.push(
            home.join(".local")
                .join("share")
                .join("OpenSCAD")
                .join("libraries")
                .join("BOSL2"),
        );
    }

    if let Some(root) = repo_root {
        candidates.push(root.join("assets").join("scad").join("libraries").join("BOSL2"));
        candidates.push(root.join("third_party").join("BOSL2"));
    }

    candidates
        .into_iter()
        .find(|dir| dir.join("std.scad").is_file())
}

/// Inspect BOSL2 version hint and key robotics modules.
#[must_use]
pub fn probe_bosl2(repo_root: Option<&Path>) -> Bosl2Info {
    let Some(dir) = locate_bosl2(repo_root) else {
        return Bosl2Info {
            found: false,
            path: None,
            library_root: None,
            version_hint: None,
            modules_present: Vec::new(),
        };
    };

    let library_root = dir.parent().map(|p| p.display().to_string());
    let version_hint = extract_bosl2_version(&dir);

    let key_modules = [
        "std.scad",
        "gears.scad",
        "screws.scad",
        "joiners.scad",
        "threading.scad",
        "walls.scad",
        "nema_steppers.scad",
        "sliders.scad",
        "hinges.scad",
    ];
    let modules_present = key_modules
        .iter()
        .filter(|m| dir.join(m).is_file())
        .map(|m| (*m).to_string())
        .collect();

    Bosl2Info {
        found: true,
        path: Some(dir.display().to_string()),
        library_root,
        version_hint,
        modules_present,
    }
}

fn extract_bosl2_version(bosl2_dir: &Path) -> Option<String> {
    for file in ["version.scad", "std.scad"] {
        let path = bosl2_dir.join(file);
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines().take(60) {
            let trimmed = line.trim();
            if trimmed.starts_with("BOSL_VERSION") && trimmed.contains('=') {
                let rhs = trimmed
                    .split_once('=')
                    .map(|(_, r)| r.trim().trim_end_matches(';').trim())
                    .unwrap_or("");
                if !rhs.is_empty() {
                    return Some(rhs.to_string());
                }
            }
        }
    }
    None
}

/// Probe both OpenSCAD and BOSL2 availability.
#[must_use]
pub fn probe_toolchain(repo_root: Option<&Path>) -> ScadToolchain {
    let openscad_bin = locate_openscad();
    let openscad_version = openscad_bin.as_deref().and_then(probe_openscad_version);
    let bosl2 = probe_bosl2(repo_root);
    let openscad_found = openscad_bin.is_some();
    let ready = openscad_found && bosl2.found;

    ScadToolchain {
        openscad_found,
        openscad_path: openscad_bin.map(|p| p.display().to_string()),
        openscad_version,
        bosl2,
        ready,
    }
}

/// Parse Customizer-style top-level parameter assignments and BOSL2 includes from `.scad` text.
#[must_use]
pub fn parse_scad_metadata(source: &str) -> (Option<String>, Vec<String>, Vec<ScadParam>) {
    let mut description: Option<String> = None;
    let mut bosl2_includes: Vec<String> = Vec::new();
    let mut params: Vec<ScadParam> = Vec::new();

    for line in source.lines().take(120) {
        let trimmed = line.trim();
        if description.is_none() && trimmed.starts_with("//") {
            let text = trimmed.trim_start_matches('/').trim();
            if !text.is_empty() && !text.starts_with('!') && !text.starts_with('[') {
                description = Some(text.to_string());
            }
            continue;
        }
        if (trimmed.starts_with("include") || trimmed.starts_with("use"))
            && trimmed.contains("BOSL2/")
        {
            if let (Some(start), Some(end)) = (trimmed.find('<'), trimmed.find('>')) {
                if end > start + 1 {
                    let inc = trimmed[start + 1..end].to_string();
                    if !bosl2_includes.contains(&inc) {
                        bosl2_includes.push(inc);
                    }
                }
            }
            continue;
        }
        if trimmed.starts_with("module ") || trimmed.starts_with("function ") {
            break;
        }
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("/*") {
            continue;
        }
        if let Some(param) = parse_param_line(trimmed) {
            params.push(param);
        }
    }

    (description, bosl2_includes, params)
}

fn parse_param_line(line: &str) -> Option<ScadParam> {
    let (code, comment) = match line.split_once("//") {
        Some((c, rest)) => (c.trim(), Some(rest.trim().to_string()).filter(|s| !s.is_empty())),
        None => (line.trim(), None),
    };
    let code = code.strip_suffix(';')?.trim();
    let (lhs, rhs) = code.split_once('=')?;
    let name = lhs.trim();
    let val = rhs.trim();
    if name.is_empty() || val.is_empty() || !is_valid_param_name(name) {
        return None;
    }
    Some(ScadParam {
        name: name.to_string(),
        default_value: val.to_string(),
        comment,
    })
}

/// Validate OpenSCAD `-D` parameter identifier (`[A-Za-z_][A-Za-z0-9_]*` or `$fn`/`$fa`/`$fs`).
#[must_use]
pub fn is_valid_param_name(name: &str) -> bool {
    if matches!(name, "$fn" | "$fa" | "$fs") {
        return true;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn validate_params(params: &BTreeMap<String, String>) -> Result<(), String> {
    for (k, v) in params {
        if !is_valid_param_name(k) {
            return Err(format!("invalid OpenSCAD parameter name '{k}'"));
        }
        if v.trim().is_empty() || v.chars().any(|c| c.is_control()) {
            return Err(format!("invalid OpenSCAD parameter value for '{k}'"));
        }
    }
    Ok(())
}

/// Discover `.scad` files under `<root>/assets/`.
#[must_use]
pub fn discover_scad_parts(root: &Path, robot_filter: Option<&str>) -> Vec<ScadPartInfo> {
    let assets_dir = root.join("assets");
    if !assets_dir.is_dir() {
        return Vec::new();
    }
    let filter_norm = robot_filter
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let mut files = Vec::new();
    collect_scad_files(&assets_dir, &mut files);
    files.sort();

    let mut parts = Vec::new();
    for file in files {
        let Ok(rel) = file.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let robot_id = rel
            .components()
            .nth(1)
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .unwrap_or_else(|| "shared".to_string());

        if let Some(ref filter) = filter_norm {
            if !robot_id.to_ascii_lowercase().contains(filter) {
                continue;
            }
        }

        let name = file
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| rel_str.clone());
        let content = std::fs::read_to_string(&file).unwrap_or_default();
        let (description, bosl2_includes, params) = parse_scad_metadata(&content);
        let uses_bosl2 = !bosl2_includes.is_empty();

        parts.push(ScadPartInfo {
            name,
            robot_id,
            rel_path: rel_str,
            uses_bosl2,
            bosl2_includes,
            description,
            params,
        });
    }
    parts
}

fn collect_scad_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if name == "libraries" || name == "target" || name.starts_with('.') {
                continue;
            }
            collect_scad_files(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("scad"))
        {
            out.push(path);
        }
    }
}

fn resolve_confined_source(root: &Path, source: &str) -> Result<PathBuf, String> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err("source path is empty".to_string());
    }
    let candidate = Path::new(trimmed);
    if candidate.is_absolute() {
        return Err("source path must be relative to the repository root".to_string());
    }
    for comp in candidate.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(format!("source path '{trimmed}' escapes repository root"));
        }
    }
    let full = root.join(candidate);
    if !full
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("scad"))
    {
        return Err(format!("source '{trimmed}' must have a .scad extension"));
    }
    if !full.is_file() {
        return Err(format!("source file not found: {}", full.display()));
    }
    Ok(full)
}

fn resolve_confined_output(
    root: &Path,
    source_full: &Path,
    output: Option<&str>,
    format: ScadFormat,
) -> Result<PathBuf, String> {
    if let Some(raw_out) = output.map(str::trim).filter(|s| !s.is_empty()) {
        let candidate = Path::new(raw_out);
        if candidate.is_absolute() {
            return Err("output path must be relative to the repository root".to_string());
        }
        for comp in candidate.components() {
            if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
                return Err(format!("output path '{raw_out}' escapes repository root"));
            }
        }
        return Ok(root.join(candidate));
    }

    let stem = source_full
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("part");
    let parent = source_full.parent().unwrap_or(root);
    let out_dir = parent.join("out");
    Ok(out_dir.join(format!("{stem}.{}", format.extension())))
}

/// Plan an OpenSCAD render invocation without executing it.
pub fn plan_render(
    root: &Path,
    source: &str,
    output: Option<&str>,
    format: Option<&str>,
    params: &BTreeMap<String, String>,
) -> Result<(PlannedScadRender, PathBuf, ScadToolchain), String> {
    validate_params(params)?;
    let fmt = ScadFormat::parse(format.unwrap_or("stl"))?;
    let source_full = resolve_confined_source(root, source)?;
    let output_full = resolve_confined_output(root, &source_full, output, fmt)?;
    let toolchain = probe_toolchain(Some(root));

    let program = toolchain
        .openscad_path
        .clone()
        .unwrap_or_else(|| "openscad".to_string());

    let mut args = vec!["-o".to_string(), output_full.display().to_string()];
    if fmt == ScadFormat::Png {
        args.push("--render".to_string());
        args.push("--imgsize=800,600".to_string());
        args.push("--autocenter".to_string());
        args.push("--viewall".to_string());
    }
    for (k, v) in params {
        args.push("-D".to_string());
        args.push(format!("{k}={v}"));
    }
    args.push(source_full.display().to_string());

    let planned = PlannedScadRender {
        program,
        args,
        source_path: source_full.display().to_string(),
        output_path: output_full.display().to_string(),
        format: fmt.extension().to_string(),
        openscadpath: toolchain.bosl2.library_root.clone(),
    };

    Ok((planned, output_full, toolchain))
}

/// Status JSON for `Command::ScadStatus`.
#[must_use]
pub fn status_json(root: &Path) -> Value {
    let toolchain = probe_toolchain(Some(root));
    let parts = discover_scad_parts(root, None);
    let bosl2_parts = parts.iter().filter(|p| p.uses_bosl2).count();
    json!({
        "success": true,
        "toolchain": toolchain,
        "workspace_root": root.display().to_string(),
        "scad_parts_count": parts.len(),
        "bosl2_parts_count": bosl2_parts,
        "note": if toolchain.ready {
            "OpenSCAD and BOSL2 are ready for parametric rendering."
        } else if !toolchain.openscad_found {
            "OpenSCAD CLI not found on PATH or standard install locations. Install OpenSCAD or set OPENSCAD_PATH."
        } else {
            "OpenSCAD found, but BOSL2 library (BOSL2/std.scad) was not found. Clone BOSL2 into Documents/OpenSCAD/libraries/BOSL2 or set BOSL2_PATH."
        }
    })
}

/// List JSON for `Command::ScadList`.
#[must_use]
pub fn list_json(root: &Path, robot_id: Option<&str>) -> Value {
    let parts = discover_scad_parts(root, robot_id);
    json!({
        "success": true,
        "robot_filter": robot_id,
        "count": parts.len(),
        "parts": parts,
    })
}

/// Render JSON for `Command::ScadRender` (dry-run unless `confirm == true`).
#[must_use]
pub fn render_json(
    root: &Path,
    source: &str,
    output: Option<&str>,
    format: Option<&str>,
    params: &BTreeMap<String, String>,
    confirm: bool,
) -> Value {
    let (planned, output_full, toolchain) = match plan_render(root, source, output, format, params)
    {
        Ok(res) => res,
        Err(err) => {
            return json!({
                "success": false,
                "error": err,
            });
        }
    };

    if !confirm {
        return json!({
            "success": true,
            "dry_run": true,
            "confirm_required": true,
            "planned": planned,
            "toolchain_ready": toolchain.ready,
            "note": "Dry run only. Pass confirm=true to invoke OpenSCAD and write the output file."
        });
    }

    if !toolchain.openscad_found {
        return json!({
            "success": false,
            "error": "OpenSCAD CLI not found; install OpenSCAD or set OPENSCAD_PATH",
            "planned": planned,
        });
    }

    if let Some(parent) = output_full.parent() {
        if let Err(err) = std::fs::create_dir_all(parent) {
            return json!({
                "success": false,
                "error": format!("failed to create output directory {}: {err}", parent.display()),
            });
        }
    }

    let started = Instant::now();
    let mut cmd = ProcessCommand::new(&planned.program);
    cmd.args(&planned.args);
    if let Some(ref lib_root) = planned.openscadpath {
        cmd.env("OPENSCADPATH", lib_root);
    }

    let out = match cmd.output() {
        Ok(o) => o,
        Err(err) => {
            return json!({
                "success": false,
                "error": format!("failed to execute {}: {err}", planned.program),
                "planned": planned,
            });
        }
    };

    let elapsed_ms = started.elapsed().as_millis() as u64;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let bytes = std::fs::metadata(&output_full).map(|m| m.len()).unwrap_or(0);
    let ok = out.status.success() && output_full.is_file() && bytes > 0;

    json!({
        "success": ok,
        "dry_run": false,
        "exit_code": out.status.code(),
        "elapsed_ms": elapsed_ms,
        "output_path": output_full.display().to_string(),
        "bytes": bytes,
        "format": planned.format,
        "stdout": stdout,
        "stderr": stderr,
        "planned": planned,
    })
}

/// Read-only CSG syntax & BOSL2 include check for `Command::ScadCheck`.
#[must_use]
pub fn check_json(root: &Path, source: &str, params: &BTreeMap<String, String>) -> Value {
    if let Err(err) = validate_params(params) {
        return json!({ "success": false, "error": err });
    }
    let source_full = match resolve_confined_source(root, source) {
        Ok(p) => p,
        Err(err) => return json!({ "success": false, "error": err }),
    };
    let toolchain = probe_toolchain(Some(root));
    let Some(program) = toolchain.openscad_path.clone() else {
        return json!({
            "success": false,
            "error": "OpenSCAD CLI not found; install OpenSCAD or set OPENSCAD_PATH",
            "toolchain": toolchain,
        });
    };

    let stamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let temp_csg = std::env::temp_dir().join(format!("robotcraft_check_{stamp}.csg"));

    let started = Instant::now();
    let mut cmd = ProcessCommand::new(&program);
    cmd.arg("-o").arg(&temp_csg);
    for (k, v) in params {
        cmd.arg("-D").arg(format!("{k}={v}"));
    }
    cmd.arg(&source_full);
    if let Some(ref lib_root) = toolchain.bosl2.library_root {
        cmd.env("OPENSCADPATH", lib_root);
    }

    let out = match cmd.output() {
        Ok(o) => o,
        Err(err) => {
            let _ = std::fs::remove_file(&temp_csg);
            return json!({
                "success": false,
                "error": format!("failed to execute {program}: {err}"),
            });
        }
    };

    let elapsed_ms = started.elapsed().as_millis() as u64;
    let csg_bytes = std::fs::metadata(&temp_csg).map(|m| m.len()).unwrap_or(0);
    let _ = std::fs::remove_file(&temp_csg);

    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let warnings: Vec<&str> = stderr
        .lines()
        .filter(|l| l.contains("WARNING:") || l.contains("ERROR:"))
        .collect();
    let has_errors = stderr.lines().any(|l| l.contains("ERROR:"));
    let ok = out.status.success() && !has_errors && csg_bytes > 0;

    json!({
        "success": ok,
        "source_path": source_full.display().to_string(),
        "elapsed_ms": elapsed_ms,
        "csg_bytes": csg_bytes,
        "warnings": warnings,
        "stdout": stdout,
        "stderr": stderr,
        "bosl2_library_root": toolchain.bosl2.library_root,
    })
}
