# GraceNet Online

Play Elden Ring online on the GraceNet server: messages, bloodstains,
summons and invasions. Works on its own or with Seamless Co-op.

Join the Discord: https://discord.gg/9SppbVmXmq

## You need

- Elden Ring, latest version
- me3 mod launcher: https://github.com/garyttierney/me3
- Seamless Co-op (only for the Seamless version)

## Download

Go to **Releases** and pick one:

- `gracenet-player.zip` for normal online play (no Seamless)
- `gracenet-seamless.zip` if you play Seamless Co-op

## Install

1. In Steam, right-click Elden Ring > Manage > Browse local files.
2. Open the `Game` folder. You should see `eldenring.exe` there.
3. Extract the files from the selected archive.

The simplest installation is to keep all three files together in the `Game` folder, next to `eldenring.exe`.

Normal (`gracenet-player.zip`):

```
ELDEN RING
└── Game
    ├── eldenring.exe
    ├── gracenet_client.dll    <- new
    ├── gracenet_client.toml   <- new
    └── gracenet.me3           <- new
```

Seamless (`gracenet-seamless.zip`). The `SeamlessCoop` folder must already be there:

```
ELDEN RING
└── Game
    ├── eldenring.exe
    ├── SeamlessCoop/
    ├── gracenet_client.dll    <- new
    ├── gracenet_client.toml   <- new
    └── seamless-gracenet.me3  <- new
```

### Optional: keep the DLL and TOML in a separate folder

GraceNet now locates its TOML file and log relative to the loaded DLL, not relative to the game's working directory. You can therefore store the DLL and its TOML together in another local folder, for example:

```
D:\GameMods\GraceNet
├── gracenet_client.dll
├── gracenet_client.toml
└── gracenet-client.log       <- created only when logging is enabled
```

Keep the `.me3` profile in the game's `Game` folder. In that profile, change the GraceNet entry under `[[natives]]` to the full path of the DLL. For example:

```toml
[[natives]]
path = "D:/GameMods/GraceNet/gracenet_client.dll"
```

Replace the example path with the actual location on your computer. In the Seamless profile, leave the `SeamlessCoop/ersc.dll` entry unchanged; only change the GraceNet DLL entry.

The new configuration filename is `gracenet_client.toml`. For compatibility with existing installations, the client will also read the old `gracenet.toml` filename from the DLL's directory when the new filename is absent.

## Play

1. Open Steam first.
2. Double-click `gracenet.me3` (normal) or `seamless-gracenet.me3` (Seamless).

Don't start the game with Steam's Play button or `ersc_launcher.exe`.
Seamless players: everyone in your group needs the same Seamless version and password, as usual.

## Configuration

The `enable_logging` option in `gracenet_client.toml` controls GraceNet's diagnostic log:

```toml
enable_logging = true
```

Set it to `false` to disable GraceNet logging. When omitted, it defaults to `true` so existing TOML files continue to log as before. The log file is written next to `gracenet_client.dll`.

## If me3 says "Steam needs to be running"

This happens when Steam is installed somewhere unusual. Create this file (make the folders if they're missing):

`%LOCALAPPDATA%\garyttierney\me3\config\me3.toml`

Put this in it, with your own paths (keep the single quotes):

```toml
steam_dir = 'D:\Steam'

[game.eldenring]
exe = 'D:\Steam\steamapps\common\ELDEN RING\Game\eldenring.exe'
skip_steam_init = true
```

## Build from source

```
cargo +nightly build --release --target x86_64-pc-windows-msvc
```

The DLL ends up in `target/x86_64-pc-windows-msvc/release/gracenet_client.dll`.

## License

See `LICENSE-NON-AI`.
