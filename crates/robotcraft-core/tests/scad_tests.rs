//! OpenSCAD + BOSL2 engine tests: metadata parsing, discovery, path confinement,
//! dry-run gating, and live OpenSCAD + BOSL2 CSG/STL checks when installed.

use databasecraft_store::DatabaseStore;
use robotcraft_core::{dispatch, scad, Command};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn store() -> DatabaseStore {
    match DatabaseStore::open_in_memory() {
        Ok(store) => store,
        Err(err) => {
            eprintln!("in-memory store: {err}");
            std::process::exit(1)
        }
    }
}

#[test]
fn parses_bosl2_includes_and_customizer_params() {
    let sample = r#"
// Parametric servo mount
include <BOSL2/std.scad>
use <BOSL2/screws.scad>

servo_len = 45.2; // body length
wall = 4.0;
$fn = 36;

module build() {
    inner_var = 99;
}
"#;
    let (desc, includes, params) = scad::parse_scad_metadata(sample);
    assert_eq!(desc.as_deref(), Some("Parametric servo mount"));
    assert_eq!(includes, vec!["BOSL2/std.scad", "BOSL2/screws.scad"]);
    assert_eq!(params.len(), 3);
    assert_eq!(params[0].name, "servo_len");
    assert_eq!(params[0].default_value, "45.2");
    assert_eq!(params[0].comment.as_deref(), Some("body length"));
    assert_eq!(params[1].name, "wall");
    assert_eq!(params[2].name, "$fn");
}

#[test]
fn discovers_saschibot_bosl2_parts() {
    let parts = scad::discover_scad_parts(&repo_root(), Some("saschibot"));
    assert!(
        parts.len() >= 4,
        "expected at least 4 saschibot .scad parts, got {}",
        parts.len()
    );
    assert!(
        parts.iter().all(|p| p.uses_bosl2),
        "all saschibot starter .scad parts should use BOSL2"
    );
}

#[tokio::test]
async fn cad_plan_lists_existing_scad_parts() {
    let store = store();
    let plan = dispatch(
        Command::GetRobotCadPlan {
            robot_id: "saschibot".to_string(),
        },
        &store,
    )
    .await;
    assert_eq!(plan["success"], true);
    assert_eq!(plan["scad_engine"], "OpenSCAD + BOSL2");
    let scad_parts = plan["scad_parts"].as_array().cloned().unwrap_or_default();
    assert_eq!(scad_parts.len(), 4);
    for part in scad_parts {
        let rel = part.as_str().unwrap_or("");
        assert!(repo_root().join(rel).is_file(), "missing scad part: {rel}");
    }
}

#[test]
fn dry_run_blocks_write_and_rejects_traversal() {
    let root = repo_root();
    let dry = scad::render_json(
        &root,
        "assets/saschibot/fabrication/scad/01_sts3215_servo_mount.scad",
        None,
        Some("stl"),
        &BTreeMap::new(),
        false,
    );
    assert_eq!(dry["success"], true);
    assert_eq!(dry["dry_run"], true);
    assert_eq!(dry["confirm_required"], true);

    let traversal = scad::render_json(
        &root,
        "../Cargo.toml",
        None,
        Some("stl"),
        &BTreeMap::new(),
        false,
    );
    assert_eq!(traversal["success"], false);

    let mut bad_params = BTreeMap::new();
    bad_params.insert("bad;name".to_string(), "1".to_string());
    let bad = scad::render_json(
        &root,
        "assets/saschibot/fabrication/scad/01_sts3215_servo_mount.scad",
        None,
        Some("stl"),
        &bad_params,
        false,
    );
    assert_eq!(bad["success"], false);
}

#[test]
fn live_bosl2_check_and_stl_render_when_toolchain_installed() {
    let root = repo_root();
    let tc = scad::probe_toolchain(Some(&root));
    if !tc.ready {
        eprintln!("skipping live OpenSCAD+BOSL2 render test: toolchain not installed");
        return;
    }

    let parts = scad::discover_scad_parts(&root, Some("saschibot"));
    for part in &parts {
        let check = scad::check_json(&root, &part.rel_path, &BTreeMap::new());
        assert_eq!(
            check["success"], true,
            "CSG check failed for {}: {}",
            part.rel_path, check
        );
    }

    // Live STL render into target/tmp so repo stays clean
    let out_rel = "target/tmp/test_sts3215_servo_mount.stl";
    let mut overrides = BTreeMap::new();
    overrides.insert("$fn".to_string(), "24".to_string());
    let render = scad::render_json(
        &root,
        "assets/saschibot/fabrication/scad/01_sts3215_servo_mount.scad",
        Some(out_rel),
        Some("stl"),
        &overrides,
        true,
    );
    assert_eq!(render["success"], true, "live STL render failed: {render}");
    assert!(
        render["bytes"].as_u64().unwrap_or(0) > 1000,
        "rendered STL unexpectedly small: {render}"
    );
    let _ = std::fs::remove_file(root.join(out_rel));
}
