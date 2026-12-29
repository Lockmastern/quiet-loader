# Quiet Loader

A utility menu for Gorilla Tag (Windows, Steam or Meta) that runs in its own window. It finds
running Mono processes, loads a small agent into the game, and controls it from outside.
Nothing is drawn in the game and nothing is written to the game folder.

## Use

1. Start Gorilla Tag and wait until you can move around.
2. Open Quiet Loader and press **Inject** on the Connect tab.
3. Closing the window leaves your settings active. Opening it again reconnects by itself.
4. **Log > Unload from game** puts back every setting the menu changed.

There are two versions with the same features:

| Version | Look | Memory |
|---|---|---|
| `quiet-loader.exe` | See-through glass, drawn by the graphics card | About 200 MB |
| `quiet-loader-lite.exe` | Classic Windows / PyQt5 style, drawn on the CPU | About 10 MB |

The light version plays a sound when it starts and when you switch tabs. It uses the first one it finds:

1. Your own `sounds\startup.wav` and `sounds\tab.wav`, in a `sounds` folder next to the exe.
2. `Windows XP Print complete.wav` and `Windows XP Ding.wav` in `C:\Windows\Media`.
3. The print and ding sounds of your Windows version.

| Tab | What it does |
|---|---|
| Dashboard | FPS, VR or monitor, game version |
| Visuals | FPS cap, render scale, quality, time of day, weather |
| Room | Join by code, leave, saved rooms, and a leaderboard: your ping, player count, code, game mode, master client, and mute, volume and report per player |

## Limits

- **Account risk:** mods can be against the game's rules. Quiet Loader does not hide from or
  interfere with the game's reporting.
- **Mute and volume** change only what you hear, until you leave the room.
- **Reports** go to the game's moderators from your account, like the in-game board. They cannot
  be taken back, and each reason can be sent once per player per room.
- **Time and weather** pause while you host a room as a subscriber, because the game would
  send your sky to players who join.
- **Room codes** go through the game's own name check and account permissions, with the same
  consequences as typing the code on the in-game computer.
- **After updating Quiet Loader**, restart the game. Mono keeps the first agent it loaded.
- **After a game update**, a feature whose game code changed is greyed out with the reason.
- Antivirus tools may flag the program because it loads code into another process.

## Build

Needs Rust (MSVC), Visual Studio C++ tools, the .NET SDK (8 or later) and an installed copy
of the game. Set `GORILLA_TAG_DIR` if the game is not in the default Meta folder.

```powershell
cargo build --release                                           # glass
cargo build --release --no-default-features --features lite     # lite
cargo test --workspace
cargo test -p quiet-loader --no-default-features --features lite
```

If the project is in OneDrive, set `CARGO_TARGET_DIR` to a folder outside it. The tests
inject into the game's real Mono runtime in a separate test process; the game is not started.

| Folder | Contents |
|---|---|
| `crates/injector` | Process detection and injection |
| `crates/protocol` | Messages between the window and the agent |
| `crates/app` | Window, pipe server, settings. `src/ui/glass` and `src/ui/lite` hold the two looks |
| `agent` | C# code that runs in the game |
| `agent-tests` | Stand-in for the game, used by the pipe test |
