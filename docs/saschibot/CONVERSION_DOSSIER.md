# Conversion Dossier: `rust-saschirob-mcp` (from `saschirob-mcp`)

**Generated:** 2026-10-22T18:39:13+02:00  
**Legacy Repo Path (100% READ-ONLY):** `D:\Dev\repos\saschirob-mcp`  
**Legacy Git Baseline:** branch `N/A` @ commit `N/A (new repo)`  
**Target Rust Repo:** `D:\Dev\repos\rust-saschirob-mcp`

---

## 1. Bucket & Privilege-Split / Hidden Binary Audit
- **Subdirectories / Native Binaries Detected:** None (Pure Python/Web legacy repo)
- **Triage Bucket:** *(Agent: confirm Bucket A / B / C1 / D before writing domain code)*

## 2. Live Service, Port & Database Contention Audit
- **Legacy Running Service / Port Check:** *(Agent: verify if legacy server or shared SQLite DB is currently open)*
- **Contention Strategy:** Shared SQLite databases opened with `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX` + `busy_timeout(5000 ms)`. Legacy repo remains 100% untouched.

## 3. Complete 1:1 MCP Tool & Portmanteau Mapping Table

| Legacy Python Tool (`@mcp.tool`) | Rust `Command` Variant | CLI Subcommand | Rust MCP Tool + Legacy Alias |
|---|---|---|---|
| *(Populate from llms-full.txt / server.py)* | | | |

## 4. Credential, `.env`, Config & Data-Path Inventory (`import.rs` Spec)
Discovered environment keys in `D:\Dev\repos\saschirob-mcp` (values redacted):
- *(None detected in .env/.env.example)*

## 5. Legacy Python Source Files Discovered (`src/`)
- *(No Python files found)*

## 6. Write-Safety & Destructive-Action Fence Design
- *(Agent: document `readonly: bool` or `SQLITE_OPEN_READ_ONLY` guards for any mutating command)*

## 7. L3 `egui` Desktop Page & Golden Snapshot Plan
- Standard pages inherited from kernel: `Crossconnect`, `Chat` (`gemma4:12b`), `Settings` (`vault.rs`), `Help`, `RawJson`.
- Domain pages to add in `crates/saschirob-app/src/app.rs`: *(Agent: list 2-4 domain tabs and `egui_kittest` snapshot names)*