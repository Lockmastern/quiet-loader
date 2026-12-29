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

## The two versions

| | `quiet-loader.exe` (feature `glass`, default) | `quiet-loader-lite.exe` (feature `lite`) |
|---|---|---|
| Look | See-through glass | Classic Windows / PyQt5 "Windows" style: gray, raised edges, blue title bar |
| Drawing | eframe + wgpu (DX12) | egui triangles drawn on the CPU (`src/lite/paint.rs`), shown with GDI |
| Memory | About 200 MB, mostly the graphics driver | About 10 MB |

- Build lite with `cargo build --release --no-default-features --features lite`. The features exclude each other.
- Pages and `app.rs` are shared. Only the look differs: `src/ui/glass` and `src/ui/lite` export the same names.
- Lite draws a frame only when something changed. `src/lite/main.rs` is its window loop.
- Lite sounds are in `src/ui/lite/sound.rs`: startup and tab changes. Buttons and toggles are silent on purpose, because I am still choosing a click sound. Keep Microsoft's recordings out of the repo.
- Finished programs go in `dist/`, which git ignores.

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
