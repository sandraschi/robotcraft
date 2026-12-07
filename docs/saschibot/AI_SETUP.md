# AI_SETUP - install saschirob-mcp for a user

You are an AI agent (Claude Code, Cursor, Codex, Copilot, ...) asked to set up
saschirob-mcp on this PC. Windows 10/11 only for now.

saschirob-mcp is a Pure-Rust MCP server (hand-rolled MCP 2026-07-28 stdio, 14 tools:
robot Demo oracles + Feetech servo bus) plus an optional egui dashboard app. No Python,
no uv, no venv - the release bundle is a zero-prerequisite binary.

If a step below has rotted (paths, versions, hashes), fall back to repo evidence
(`Cargo.toml`, `mcpb/manifest.json`, `installer/installer.nsi`) and say what you did -
but never improvise outside the ground rules.

## 0. Capability check (first, always)

- **No shell, no filesystem writes, no downloads** (e.g. Claude Desktop chat with no
  filesystem MCP): stop, hand the human the single-step path. You have no hands.
- **Shell + filesystem + network**: continue below.

## 1. Ground rules

- Narrate in plain words before each step. Ask before changing any MCP client config.
- No elevation, no system-setting changes, nothing exposed beyond `127.0.0.1`.
- A quiet step is not a hung step (release build takes ~1 min). Never kill it.
- Never "fix" problems by editing repo source.

## 2. Single-step path (works for everyone, including handless setups)

The human does this - no agent powers needed:

1. Download `rust-saschirob-mcp.mcpb` from
   `https://github.com/sandraschi/rust-saschirob-mcp/releases/latest`
   (or run the `install.ps1` from the same page).
2. Double-click the `.mcpb`, or run the installer script.
3. Fully quit Claude Desktop (tray → Quit) and relaunch.

## 3. Facts for hands (derive the rest from these + the tree)

- Repo: `https://github.com/sandraschi/rust-saschirob-mcp`
- Source build (needs Rust 1.80+): `cargo build --release --workspace`
  → `target\release\rust-saschirob-mcp.exe` (MCP server),
  → `target\release\saschirob-app.exe` (dashboard, optional GUI).
- Release bundle: `rust-saschirob-mcp.mcpb` unpacks to `server\rust-saschirob-mcp.exe`.
- MCP registration: stdio, command = exe path, args = `["mcp"]`.
  Desktop config `%APPDATA%\Claude\claude_desktop_config.json` → `mcpServers.saschirob`;
  Claude Code → `claude mcp add saschirob -- <exe> mcp`; Cursor → `.mcp.json`.
- Dashboard needs nothing but the exe; it is not required for MCP use.

## 4. Proof (mandatory)

```powershell
'{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' | <exe> mcp
```

Report success only when `tools/list` returns all 14 tools. Otherwise do not claim
the install worked.

## 5. Stop conditions (hand back quoting output)

- Hash mismatch on a release asset: stop, report expected vs actual.
- Proof fails: stop, attach exact output. Never fix by editing source.
- Full-app installer wanted but no `makensis` here: say so, fall back to the exes above.
- Full procedure for humans: `INSTALL.md`. Problems: `docs/TROUBLESHOOTING.md`.
