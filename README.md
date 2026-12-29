# Quiet Loader

A utility menu for Gorilla Tag (Windows, Steam or Meta) that runs in its own window. It finds
running Mono processes, loads a small agent into the game, and controls it from outside.
Nothing is drawn in the game and nothing is written to the game folder.

## Use

1. Start Gorilla Tag.
2. Open Quiet Loader. It loads the menu by itself. You can also press **Load** on the Log tab.
3. Closing the window leaves your settings active. Opening it again reconnects by itself.
4. **Unload** on the Log tab puts back every setting the menu changed.

It does not need BepInEx or any other mod loader, and it also works next to them.

The window is drawn on the CPU in classic Windows / PyQt5 style and needs about 10 MB of memory. It plays a
sound when it starts and when you switch tabs, using the first one it finds:

1. Your own `sounds\startup.wav` and `sounds\tab.wav`, in a `sounds` folder next to the exe.
2. `Windows XP Print complete.wav` and `Windows XP Ding.wav` in `C:\Windows\Media`.
3. The print and ding sounds of your Windows version.

| Tab | What it does |
|---|---|
| Dashboard | FPS, FPS cap, render scale, quality, save power in the background, game volume, mute in the background, remember settings |
| Room | Join by code, leave, saved rooms, and a leaderboard: your ping, player count, code, game mode, master client, and for each player their color, platform, live voice level, mute, volume and report. Also mute everyone, and join and leave messages |
| Movement | Speed boost, gravity, fly, go through walls while flying, platforms, disable tag freeze |
| Visual | Time of day, weather, no fog, no particles, black and white, names above players, ESP (box, skeleton or chams), lines to players |
| Advantage | Nothing yet |
| Stealth | Clean Traces and Self Destruct, see below |
| Misc | Controller vibration |
| Log | Load and unload, load automatically, game version, Mono processes, and what happened so far |

**Load automatically** is on by default. It loads the menu once Gorilla Tag has run for 15 seconds. After
Unload it stays unloaded until the game restarts or you press Load.

**Clean Traces** unloads the menu, deletes `%APPDATA%\QuietLoader` and clears the log. **Self Destruct** does the
same, then deletes `startup.wav` and `tab.wav` in the `sounds` folder and the exe itself. Both remove only
Quiet Loader's own files. Records kept by Windows or the game stay.

## Limits

- **Account risk:** mods can be against the game's rules. Quiet Loader does not hide from or
  interfere with the game's reporting.
- **Movement, ESP and lines to players** work while you are alone, in private rooms and in modded rooms. In normal
  public rooms they pause, because the other players did not agree to play with mods.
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
cargo build --release     # quiet-loader-lite.exe
cargo test --workspace
```

If the project is in OneDrive, set `CARGO_TARGET_DIR` to a folder outside it. The tests
inject into the game's real Mono runtime in a separate test process; the game is not started.

| Folder | Contents |
|---|---|
| `crates/injector` | Process detection and injection |
| `crates/protocol` | Messages between the window and the agent |
| `crates/app` | Window, pipe server, settings. `src/ui/lite` is the look. `src/ui/glass` is an older one that needs 200 MB |
| `agent` | C# code that runs in the game |
| `agent/Modules` | One class per module |
| `agent-tests` | Stand-in for the game, used by the pipe test |

## Add a module

1. Write a class in `agent/Modules` that extends `Module`: its id, name, text, category (the tab) and group, `Apply` to switch it on and
   `Undo` to put everything back. `EveryFrame` and `EveryPhysicsStep` are there for what must run more often. Give it `Min` and `Max` for a slider, or `Choices` for a list.
2. Add it to the list in `Runner.Awake`, next to the others of its group.
3. Raise the version in `Cargo.toml` and `agent/QuietAgent.csproj`, then restart the game.

The app lists it by itself, remembers its setting and switches it on again when it connects.
