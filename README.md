# GraceNet Online

Play Elden Ring online on the GraceNet server: messages, bloodstains,
summons and invasions. Works on its own or with Seamless Co-op.

Join the Discord: https://discord.gg/VJD644ckvQ

## You need

- Elden Ring (Steam, latest version)
- Seamless Co-op for the Seamless version
- Steam must be running before starting the game

## Seamless Co-op: recommended launcher

The upstream 0.2.0 add-on provides its own launcher, so ME3 is not required
for this route. The launcher starts the game suspended, loads Seamless Co-op
first, then loads GraceNet. This order is intentional.

1. Open the Elden Ring `Game` folder (the folder containing `eldenring.exe`).
2. Extract the package so it has this default layout:

```
Game
├── eldenring.exe
├── SeamlessCoop\
│   └── ersc.dll
├── gracenet_launcher.exe
├── gracenet_launcher.toml
└── GraceNet\
    ├── gracenet_client.dll
    ├── gracenet_client.toml
    └── mods\
```

3. Open `gracenet_launcher.toml` beside the launcher. By default it contains:

```toml
plugin_dir = 'GraceNet'
```

The path points to the folder containing `gracenet_client.dll` and
`gracenet_client.toml`. You may move the whole `GraceNet` folder to any
other plugin directory and set an absolute path, for example:

```toml
plugin_dir = 'D:/GameMods/GraceNet'
```

Relative paths are resolved from the `Game` folder. A single-quoted Windows
path such as `'D:\\GameMods\\GraceNet'` also works.

4. Start Steam, then double-click `gracenet_launcher.exe`.

Do not start the game with Steam's Play button or `ersc_launcher.exe` when
using this launcher. Do not run this launcher and the ME3 profile below at
the same time.

### Optional extra DLL mods

Put extra DLL mods into `<plugin_dir>\\mods`. The launcher loads DLL files
there and in their immediate subfolders, after GraceNet. It does not replace
ME3/ModEngine for loading asset mods.

## Optional ME3 route

For users who need ME3 to manage their other mods, the repository also
contains `seamless-gracenet.me3`. It loads `SeamlessCoop/ersc.dll` first,
then GraceNet. Change the second `[[natives]]` path to the absolute path of
your external `gracenet_client.dll` when it is not inside the Game folder.
Use either this ME3 route or `gracenet_launcher.exe`, never both together.

The ME3 profile is an alternative compatibility route; the recommended
upstream route is the dedicated launcher.

## GraceNet client configuration

The configuration file is stored next to the DLL and is named
`gracenet_client.toml`. The client also accepts the older upstream name
`gracenet.toml` as a fallback; the new filename takes precedence when both
are present.

`enable_logging` controls GraceNet diagnostic output:

```toml
enable_logging = true
```

Set it to `false` to prevent creation of `gracenet-client.log` and disable
GraceNet's diagnostic panic/exception hooks. If omitted, it defaults to
`true` for compatibility with existing configs.

The client redacts both key fields from its `Debug` output. Keep the
configuration file in the same folder as the DLL.

The new appraisal hook stores already-rated bloodmessage keys in
`gracenet-rated.txt` beside the DLL. This is separate from Elden Ring
character save data.

## Normal online play

The normal (non-Seamless) version continues to use `gracenet.me3` and the
ME3 launcher. Follow the upstream release package layout for that mode.

## Build from source

Build the client DLL:

```powershell
cargo +nightly test --locked --target x86_64-pc-windows-msvc
cargo +nightly build --locked --release --target x86_64-pc-windows-msvc
```

Build the Seamless launcher:

```powershell
cargo +nightly test --locked --manifest-path launcher/Cargo.toml --target x86_64-pc-windows-msvc
cargo +nightly build --locked --release --manifest-path launcher/Cargo.toml --target x86_64-pc-windows-msvc
```

## License

See `LICENSE-NON-AI`.
