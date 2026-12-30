# Quiet Loader

A utility menu for Gorilla Tag (Windows, Steam or Meta) that runs in its own window. It finds
running Mono processes, loads a small agent into the game, and controls it from outside.
The same menu also opens inside the game. Nothing is written to the game folder.

## Use

1. Start Gorilla Tag.
2. Open Quiet Loader. It loads the menu by itself. You can also press **Load** on the Log tab.
3. Closing the window leaves your settings active. Opening it again reconnects by itself.
4. **Unload** on the Log tab puts back every setting the menu changed.

## In-game menu

Press **Y** (controller or keyboard) to open or close the same window inside the game. Quiet Loader has to stay
open, but it can be minimized. Only you can see the menu.

| | VR | Monitor |
|---|---|---|
| Point | A ray from your right index finger | Mouse |
| Click, drag sliders | Right trigger | Left mouse button |
| Scroll | Drag the page with the trigger, hold an arrow at the top right, or stick | Mouse wheel, or the same |
| Type a room code | Small keyboard below the menu, shown when you click the text box | Same |

The X closes only the menu in the game. While it is open, buttons do not trigger modules. You can turn it off under Settings > Menu.

To scroll, hold the trigger and drag the page, hold one of the two arrows at the top right, or use a stick.
If a worn stick reports a push that nobody makes, its position when the menu opens counts as its middle.
Settings > Menu sets how far the stick has to move, how large the menu is, and turns stick scrolling off.

### Notifications

Small cards in a corner of your view show joins, tags, modules that turn on, off or pause, and errors, without opening
the menu. Only you see them. Settings > Notifications sets the corner and the time and turns them off, and Settings > Sounds has the volume.

### The window

It does not need BepInEx or any other mod loader, and it also works next to them.

The window is drawn on the CPU in classic Windows / PyQt5 style and needs about 10 MB of memory, and a few MB more while the in-game menu is open.

**Themes.** Settings > Theme has eight color schemes. New theme makes a copy whose five colors and edges you
can change, by hand or in VR. The menu in the game can have a theme of its own. If a text color could not
be read on its background, a similar one is used.

**Configs.** Settings > Configs saves your modules with their sliders, the performance and sky settings and the
theme under a name, as many as you like.

**Sounds.** Settings > Sounds has a volume for startup, tabs, clicks and notifications. The first file found is played:

1. The file picked for it under "Your own sounds". Put audio files of any common format in the `sounds` folder next to the exe
   (the page opens it). The one for notifications plays in the game, for up to 3 seconds.
2. `sounds\startup.wav`, `sounds\tab.wav` and `sounds\click.wav`.
3. For clicks, `crates/app/assets/local/click.wav`, if it was there when the program was built. It is not in this repository.
4. Sounds that Windows has in `C:\Windows\Media`, such as the XP print and ding sounds.

| Tab | What it does |
|---|---|
| Dashboard | FPS, ping, time played, tags, times tagged and top speed since the game started, a graph of FPS and ping for the last 5 minutes, FPS cap, render scale, quality, save power in the background, game volume, mute in the background, and your favorites |
| Mods | Every module in one place: search, favorites, and what is on, with a button that turns all of them off. The star beside a module, on any tab, makes it a favorite |
| Room | Join by code, leave, saved rooms, and a leaderboard: your ping, player count, code, game mode, master client, and for each player their color, platform, live voice level, mute, volume and report. Also mute everyone, messages when someone joins, leaves, gets tagged or becomes master, loud voice limiter, only hear nearby players, focus voice, who is talking, quieter hand taps, and your last 20 rooms with who was there and a Rejoin button |
| Movement | Speed boost, speed limit, pull mod, gravity, slow fall, bounce, fly, go through walls while flying, swim in air, web swing, glide, air control, air brake, jetpack, dash, grappling hook, checkpoint, race timer with a ghost of your best run, rewind, platforms, wall walk, surface grip, long arms (put both hands on your head for normal length), disable tag freeze |
| Info | Every player with their color. Get ID shows and copies a player's ID, Get all IDs writes them to `Documents\Quiet Loader\player-ids.txt`, Check and Check all look for signs of mods. Save a player to give them a nickname and a note, and get a notification when they are in your room. Checks can also run on their own for everyone who joins |
| Visual | Your gorilla's color, time of day, weather, no fog, no particles, black and white, color filter, names above players, name details, hide cosmetics, ESP (box, skeleton, chams or hitbox), distance, lines to players, player trails, radar, ESP colors, crosshair, readout (FPS, ping, speed, clock), hand trails, landing marker, speed lines |
| Advantage | Tag reach, show tag reach, in reach light, tag counter, tagger alarm, tagger arrows, nearest player line, players left, survival timer, escape arrow, tagger distance, tag gun |
| Master | Host of a room only: make a player "it" or infect/cure them, new round, tag everyone (private rooms only), freeze everyone briefly, players needed for infection, time between tags, and time of day and weather. Tags and rounds reach everyone; time and weather reach others only with the game's subscription, and only you otherwise |
| Fun | Punch launch, rocket jump, ghost monke, dances (griddy, wave, T-pose, spin), color cycle, air drawing |
| Stealth | Clean Traces and Self Destruct, see below |
| Misc | Soundboard and music player (to any output device), controller vibration, music volume, break reminder, lag warning, controller battery warning, coordinates |
| Keybinds | Change the button of anything a module does, for keyboard and mouse and for controllers, and give any module a button that switches it on and off |
| Settings | Load automatically, remember settings, tell me about new versions, panic key, streamer mode, configs, themes, sounds, in-game menu, always on top, start minimized, notifications |
| Log | Load and unload, game version, Mono processes, and what happened so far |
| Computer | On its own at the right: the screen of the computer in the game, and a keyboard that presses its keys |

**Load automatically** is on by default. It loads the menu once Gorilla Tag has run for 15 seconds. After
Unload it stays unloaded until the game restarts or you press Load.

**Clean Traces** unloads the menu, deletes `%APPDATA%\QuietLoader` and clears the log. **Self Destruct** does the
same, then deletes `startup.wav`, `tab.wav` and `click.wav` in the `sounds` folder and the exe itself. Both remove only
Quiet Loader's own files. Records kept by Windows or the game stay.

**Panic key** (F8) switches every module off and minimizes the window. **Streamer mode** hides player names and room
codes in the window, the in-game menu and notifications. Both only change what is on your own screen.

### Buttons

| Module | VR | Monitor |
|---|---|---|
| Fly | Hold A | WASD, Space, Ctrl, arrows to turn |
| Jetpack | Hold X | Hold Space |
| Dash | B | F |
| Grappling hook | Hold right trigger | Hold right mouse button |
| Web swing | Hold a trigger, either hand | Hold right mouse button |
| Pull mod | Hold right grip while you push off | |
| Glide | Spread your arms while falling | Hold Shift |
| Air control | Left stick | WASD |
| Air brake | Press left stick | Hold B |
| Rewind | Press right stick | Hold V |
| Wall walk | Hold left grip | Hold G |
| Platforms | Hold either grip | |
| Checkpoint | Hold left trigger to save, tap to return | R saves, T returns |
| Race timer | X sets the start, B the finish | K sets the start, L the finish |
| Air drawing | Hold right trigger, B undoes | Hold C, Z undoes, X clears |

These are the buttons at first. **Keybinds** changes each of them, and gives any module a button that switches it on and
off, back to the value it had last. The tab says so when two things that are on share a button. Y, F8 and Esc cannot be chosen.

While web swing and the grappling hook or the checkpoint share a button, web swing gets it. So does pull mod with platforms.

## Limits

- **Account risk:** mods can be against the game's rules. Quiet Loader does not hide from or
  interfere with the game's reporting.
- **Speed** is visible to others, and the game checks for unusual speed. A high speed limit is a risk to your account.
- **Modules work in every room**, normal public ones included. The tag gun is the exception: it works only while you are alone, in
  private rooms and in modded rooms.
- **The Master tab** works when you are the host of a room, and changes the game for everyone in it. Tag everyone works only
  in private rooms. The tab uses the game's own host controls and puts everything back when you unload.
- **The mod check** reads what the game already shares: network properties, cosmetics and one known event. It misses mods that
  do not show themselves, and a finding is not proof.
  Others cannot see that you have it, unless you switch that on in the Info tab. **Your own list**, `%APPDATA%\QuietLoader\checks.txt`,
  adds labels to look for or ignores built-in ones. Info > Edit opens it and it explains itself.
- **Friends, saved players and last rooms** are in `%APPDATA%\QuietLoader\players.json` and never leave your computer. Clean Traces deletes them.
- **The soundboard and music player** play on your computer, through the output device you pick on Misc > Audio. Point it at a
  virtual audio cable set as the game's microphone to let friends hear it; otherwise only you do.
- **Dances** move the arms of your gorilla, and the game sends those to the others in the room. **Color cycle** reaches others only
  while you are near the computer or a wardrobe, at most every 2 seconds, and never changes your saved color. **Race timer** and
  **air drawing** are only for you.
- **Mute and volume** change only what you hear, until you leave the room.
- **Reports** go to the game's moderators from your account, like the in-game board. They cannot
  be taken back, and each reason can be sent once per player per room.
- **Time and weather** are normally yours alone, but if you host a room as a subscriber, the game may
  send your sky to players who join.
- **Room codes** go through the game's own name check and account permissions, with the same
  consequences as typing the code on the in-game computer.
- **After updating Quiet Loader**, restart the game. Mono keeps the first agent it loaded.
- **After a game update**, a feature whose game code changed is greyed out with the reason.
- Antivirus tools may flag the program because it loads code into another process.

## Friends

- **Add:** click the star beside a player on the Room or Info tab, paste a friend code, or pick people from `player-ids.txt`. A friend is
  known by the player ID, so a new name does not matter.
- **Info > Friends** shows who is in your room, when you last met the others and how long you played together. You can give each a
  nickname and a note, and be told when they come in.
- **In the game**, friends have a color of their own in ESP, distance, lines, trails, the radar and names, where they also get a `*`.
- **Invites:** Copy invite makes a short text with your ID, name and room. Your friend pastes it and presses Join.

Quiet Loader cannot see where friends are when you are not in the same room. It does not look for people and keeps no list of
the rooms they were in.

## New versions

Once a day Quiet Loader asks GitHub for the number of the latest release, and tells you if it is newer than yours. It sends nothing about you
and never downloads anything. Settings > Tell me about new versions switches it off.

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
