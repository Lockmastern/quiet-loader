# Handoff prompt

Paste everything below into a new agent.

---

You are taking over **Quiet Loader**, an external utility menu for Gorilla Tag on Windows.

- Code: https://github.com/Lockmastern/quiet-loader (branch `main`)
- Read `README.md` first, then the files named below. Check `git log` for the current state.

## What it is

A Rust window (egui) finds running Mono processes, injects a small C# agent into Gorilla Tag from memory, and controls it over two named pipes (one JSON message per line). The same menu also opens inside the game. Nothing is written to the game folder.

| Path | Contents |
|---|---|
| `crates/injector` | Process detection, Mono exports, x64 stub, injection |
| `crates/protocol` | Messages. Keep in step with `agent/Runner.cs` |
| `crates/app/src/app.rs` | App state: scanning, injecting, connection, settings |
| `crates/app/src/ui/` | One file per tab: dashboard, visuals, room, log (also loads and unloads), `master.rs`, `audio.rs`. `modules.rs` draws Movement, Advantage, Fun, Stealth, Misc and the modules inside the other tabs |
| `crates/app/src/audio.rs` | Soundboard and music engine: waveOut playback to a chosen device, Media Foundation decodes any format. App-side only, no agent protocol |
| `agent/` | C# agent, one feature per file. Built and embedded by `crates/app/build.rs`. `Features/Master.cs` is the host-only Master tab |

## What I decided

- Modules are sorted into tabs: Room, Movement, Visual, Advantage, Stealth and Misc, in that order. General ones are on the Dashboard, which is always first. The Mods tab (`ui/mods.rs`) lists all of them again, with search, favorites and what is on. Settings and Log are last, and Computer is alone at the right. Tabs get narrower when the window does. Many more are planned.
- The menu loads by itself (`App::auto_load`): not before the game has run for 15 seconds, at most 3 tries, and not again after Unload.
- Keybinds: the agent holds the buttons (`Controls.Uses` in `Modules/Input.cs`, `Features/Keybinds.cs`), the app saves only what differs from the usual ones and sends it on connecting. A button that switches a module only tells the app, which switches it, so both agree. A new module action needs a line in `Controls.Uses`, in the order of the enum, and `Controls.How` in its description.
- Settings > General has a panic key (F8, `hotkey.rs`) and a streamer mode (`App::shown`). It only covers my own screen.
- Stealth has Clean Traces and Self Destruct (`ui/stealth.rs`, `remove.rs`). They delete only Quiet Loader's own files by exact path, never the source and never records of Windows or the game. Try Self Destruct only on a copy of the exe.
- Modules no longer pause in normal public rooms: I made `ModuleHost.RestrictedAllowed` always true, and removed the private-room check from `Master.Blocked`. The tag gun (`TagGun.Allowed`) and tag everyone (`Master.TagEveryone`) have their own checks. Keep those.
- Window has no title bar. Minimize, maximize and close sit inside it.
- No camera features (removed on request).
- The Room tab has join/leave on top, then a leaderboard with ping, player count, code, mode, report and master client. Each row (`ui/player.rs`) has a gorilla head in the player's color, a platform icon, the name, and one voice control: the speaker mutes, the light bar is the volume you set, and the dark bar is how loud they are. I supplied the gorilla and the platform icons as pixel art (`crates/app/assets`), shown at one point per pixel. The gorilla is two pictures: `monke_fur.png` is tinted with the player's color, `monke_face.png` is not.
- The light version is the only one in use. The glass version is dropped because of its 200 MB: do not build, check or update it.
- It must work without BepInEx. Never add a dependency on BepInEx or Harmony.

## The two versions

| | `quiet-loader.exe` (feature `glass`, retired) | `quiet-loader-lite.exe` (feature `lite`, default) |
|---|---|---|
| Look | See-through glass | Classic Windows / PyQt5 "Windows" style: gray, raised edges, blue title bar |
| Drawing | eframe + wgpu (DX12) | egui triangles drawn on the CPU (`src/lite/paint.rs`), shown with GDI |
| Memory | About 200 MB, mostly the graphics driver | About 10 MB |

- `cargo build --release` builds lite.
- Pages and `app.rs` are shared. Only the look differs: `src/ui/glass` and `src/ui/lite` export the same names.
- Lite draws a frame only when something changed. `src/lite/main.rs` is its window loop.
- Sounds are in `src/ui/lite/sound.rs`. It changes the samples to set the volume, because `PlaySoundW` has none. The click comes from `crates/app/assets/local/click.wav`, which git ignores and `build.rs` puts in the program if it is there. Keep that file and Microsoft's recordings out of the repo.
- Colors: draw only with `look()` from `src/ui/lite/theme.rs`, never with fixed colors. It works out all shades from the five colors in `src/themes.rs`. `theme::choose` runs at the start of every frame, because the window and the menu in the game can have different themes.
- Configs and own themes are in `settings.rs`. Built-in themes have id 0 and are told apart by name. Configs keep a copy of their theme, but the newest version of it wins.
- The glass version no longer compiles, because the shared pages now use `look()`.
- Finished programs go in `dist/`, which git ignores.

## In-game menu

The panel uses the normal depth test, so hands and bodies cover it. `Menu.Fit` moves it closer when a wall is in the way. `Controls.Stick` takes drift out of stick scrolling.

Y opens it. It is the real `App`, drawn a second time: `src/lite/panel.rs` has its own egui context and picture, and `ui/keyboard.rs` is the keyboard under it. Pictures go to the game through shared memory with a random name (number, width, two heights, then two pictures used in turn). The game reports the pointer in picture pixels over the pipe. `agent/Features/Menu.cs` shows the picture, `Modules/Finger.cs` aims the ray and `Modules/Input.cs` reads all buttons. Modules must read buttons through `Controls`, which stays silent while the menu is open.

The picture on a monitor comes from the game's "Shoulder Camera", not `Camera.main`. Use `Draw.View()`.

## Modules

`agent/Modules` has one class per module. `ModuleHost` runs them and describes them to the app, which lists each one in the tab of its `Category`, so a new module needs no Rust code. The README explains how to add one. Check each one in the running game: "lower texture detail" and "turn off edge smoothing" were removed because they changed a setting but nothing on screen, and "full brightness" was dropped because light maps and ambient light could not brighten the map.

The game overwrites `GTPlayer.jumpMultiplier` and `maxJumpSpeed` every frame, so speed boost uses `siJumpMultiplier`. ESP, lines, names and disable tag freeze were tried on a stand-in, not on real players, and everything that needs a controller, the in-game menu included, with simulated buttons and not in VR.

The game caps a push-off at `maxJumpSpeed` in `GTPlayer.LateUpdate`. `SpeedLimit` (`Modules/Launch.cs`) gives the rest back in the frame after, when `didAJump` is set. A module that takes a button from another names it in `Replaces`, and the user gets a notification.

## Master

`agent/Features/Master.cs` drives the Master tab. It is **host-only**: `Master.Blocked()` returns a reason unless you are in a room and `IsMasterClient`. It uses the game's own `GorillaTagManager` (`ChangeCurrentIt`, `AddInfectedPlayer`, `ResetGame`), `RoomSystem.SendStatusEffectToPlayer` (reached by reflection; `RoomSystem` is global-namespace internal and `StatusEffects` is an inaccessible nested enum), and `BetterDayNightManager` for sky.

Freeze uses the game's `FrozenTime` status effect, which self-clears after `freezeDuration`, so it cannot trap anyone; a 30 s cooldown stops spamming. Time and weather are networked to others only when the master is a game **subscriber** (`SubscriptionManager.IsPlayerSubscribed`); for a non-subscriber the game holds the change "pending" and only the master sees it. We do not spoof subscription: `Master.cs` sends networked when `IsLocalSubscribed()`, else sets it locally. Kick/crash/lag/trap/take-master were asked for and refused: they attack other players.

## Info, checker and computer

- `Features/Checker.cs` has its own signature list. Its keys are common knowledge among modders, not confirmed.
- `players.rs` has notes by player ID and the last rooms, `checks.rs` reads the user's own list. The app looks at the file every 2 seconds and sends it as `SetChecks`. The `QuietChecker` label is off by default.
- `Features/Computer.cs` mirrors `GorillaComputer.screenText` and `functionSelectText`, and calls `PressButton`. The game has no comma, period, left or right key.
- `GorillaComputer.UpdateColor` only remembers the numbers. Changing the color takes the prefs, `GorillaTagger.UpdateColor` and `RPC_InitializeNoobMaterial`, as in the game's `GrabbingColorPicker`.
- The game poses the local rig in `VRRig.PostTick`, not `LateUpdate`. Ghost monke takes the rig off `TickSystem<object>`.
- Dances call `VRRig.PostTick` themselves, then move `rigTarget` of the hands, which the arms follow and `SerializeWriteShared` sends. On a monitor, look at them with ghost monke on and fly backwards.
- `RPC_InitializeNoobMaterial` counts only near the computer or a wardrobe, so color cycle sends it only there.
- A notification sound is one line of about 180 KB, so `Pipes.MaxLine` is 1 MB.

## Notifications

`App::toast` sends a card to `agent/Features/Notifications.cs`. Agent messages also go through the app, so streamer mode can hide names. The app sends them without a label: an unlabeled command that fails must never notify, or it would do so for ever. Agent log levels: "notice" and "warning" also show in the game, "outside" only in the window.

## Voice and platform

`agent/Features/Voices.cs` sends voice levels up to 12 times a second in their own message, because the state report runs only 4 times a second. The platform comes from the game's `platform` player property. It is not clear that other players always share it. If it is missing, it is guessed from login items (`S. FIRST LOGIN`, `FIRST LOGIN`), which is common knowledge among modders and not confirmed in the game's code. The app then says "Probably".

## Traps

- The game takes about a minute to load. An agent injected before that answers only once it is done.

- **An agent change needs a game restart.** Mono caches assemblies by name. The app compares the agent version with its own, so bump both `Cargo.toml` and `agent/QuietAgent.csproj` when the agent changes, and neither when it does not.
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

## Friends

- `Note.friend` in `players.rs`; players saved before 0.7.0 are in the same list without it. Times change at most once a minute, so
  `players.json` is not written with every report.
- The app sends IDs and nicknames with `set_friends`. `Friends.Is` in the agent looks each player up once per room.
- `friends.rs` reads codes, invites and the ID file. Their text comes from outside: keep the limits there.
- On purpose there is no search for a player, no list of the rooms someone was in and no automatic adding, because that would help people
  follow players who never agreed. The game's own friends server (`FriendBackendController`) has status and rooms with privacy settings,
  if that is ever wanted.

## Releases

- The update check (`update.rs`) reads the tag of the latest GitHub release, such as `v0.6.0`. Drafts and prereleases do not count.
- Build a release exe from a fresh clone, so `crates/app/assets/local` is not in it, and with `--remap-path-prefix` for the user folder,
  because Rust puts source paths in the exe.
- Session stats are static in the agent and last until the game closes. Tags come from `TagWatch`, which the tag counter uses too.

## Never tested

The leaderboard with real players (voice level, platform, microphone, mute, volume, report delivery); tagging real players; tag counter, who is talking and focus voice; pulling, swinging, gliding and stick presses in VR; long arms, the ray and the battery warning in VR; corner resizing by hand; injection into the Meta copy. Master (tag/infect/cure, new round, freeze everyone, players-needed and cooldown, time and weather as host) was never tried against real players or a real subscription; long arms returning to normal with both hands on the head; the Fun modules (punch launch, rocket jump); what others see of the dances and the color cycle; race and air drawing buttons in VR; tags and times tagged in the session stats; friends in a real room (stars, alerts, colors, `*` names, time together, joining by invite); checks on joiners in a real room; the soundboard and music player out of a chosen device into the game through a virtual audio cable. All of 0.5.0 in the running game: tag gun, tag everyone, ghost monke, color, the mod check, player IDs, the computer tab and the notification sound.
