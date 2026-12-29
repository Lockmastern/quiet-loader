# Handoff prompt

Paste everything below into a new agent.

---

You are taking over **Quiet Loader**, an external utility menu for Gorilla Tag on Windows.

- Code: https://github.com/Lockmastern/quiet-loader (branch `main`)
- Read `README.md` first, then the files named below. Check `git log` for the current state.

## What it is

A Rust window (egui) finds running Mono processes, injects a small C# agent into Gorilla Tag from memory, and controls it over two named pipes (one JSON message per line). Nothing is drawn in the game and nothing is written to the game folder.

| Path | Contents |
|---|---|
| `crates/injector` | Process detection, Mono exports, x64 stub, injection |
| `crates/protocol` | Messages. Keep in step with `agent/Runner.cs` |
| `crates/app/src/app.rs` | App state: scanning, injecting, connection, settings |
| `crates/app/src/ui/` | One file per tab: connect, dashboard, visuals, room, log |
| `agent/` | C# agent, one feature per file. Built and embedded by `crates/app/build.rs` |

## What I decided

- No movement mods. Local changes only.
- Window has no title bar. Minimize, maximize and close sit inside it.
- No camera features (removed on request).
- The Room tab has join/leave on top, then a leaderboard with ping, player count, code, mode, mute, volume, report and master client.
- The glass version stays available.

## Current work

I asked for a **new version with a PyQt5-style look that uses far less memory** than the glass version, which needs about 200 MB, mostly because of the DirectX 12 graphics driver.

Chosen approach, still in Rust because Python and Qt would add their own memory:

1. Cargo features: `glass` (default: eframe + wgpu) and `lite` (egui + egui-winit + winit, no graphics API).
2. Lite draws egui's triangles on the CPU into a pixel buffer and shows it with GDI `SetDIBitsToDevice`. It redraws only when the picture changes.
3. Both versions share the pages and `app.rs`. Only the look differs: theme, control drawing and layout. Lite copies PyQt5's dark "Fusion" style: tabs on top, group boxes, check boxes, radio buttons, status bar, square corners.
4. Output: `dist/quiet-loader-lite.exe` next to `dist/quiet-loader.exe`.

Look at `git log` and `git status` to see how much of this is done.

## Traps

- **An agent change needs a game restart.** Mono caches assemblies by name. The app compares the agent version with its own, so bump both `Cargo.toml` and `agent/QuietAgent.csproj` when the agent changes, and neither when it does not.
- **Glass:** OpenGL shows black on this AMD card. It needs DX12 with `DxgiFromVisual`, plus the black class brush in `glass.rs`.
- **The agent compiles against the installed game**, by default the Meta copy. Set `GORILLA_TAG_DIR` to use the Steam copy.
- If the project is in OneDrive, put build output elsewhere with `CARGO_TARGET_DIR` or an untracked `.cargo/config.toml`.
- `cargo test --workspace` injects into a separate test process, not the game.
- Do not click in a copy of the app I am using. Simulated clicks are also unreliable in an idle window. Test controls with egui unit tests, as in `ui/room.rs`.
- Close only programs you started.

## Limits to keep

- Do not add anything that gets around bans or account restrictions.
- Never touch, hide from or patch `MonkeAgent` (the game's report system).
- Never send test reports about real players. Keep reporting manual: one player and one reason at a time.
- Ask before moving any files in the game folder.

## Never tested

The live leaderboard, mute, volume and report delivery with real players; VR; corner resizing by hand; injection into the Meta copy.
