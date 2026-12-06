# GraceNet Online

Play Elden Ring online on the GraceNet server: messages, bloodstains,
summons and invasions. Works on its own or with Seamless Co-op.

Join the Discord: [[https://discord.gg/9SppbVmXmq](https://discord.gg/VJD644ckvQ)]

## You need

- Elden Ring, latest version
- me3 mod launcher: https://github.com/garyttierney/me3 (only for the normal version)
- Seamless Co-op (only for the Seamless version, which needs no me3)

## Download

Go to **Releases** and pick one:

- `gracenet-player.zip` for normal online play (no Seamless)
- `gracenet-seamless.zip` if you play Seamless Co-op

## Install

1. In Steam, right-click Elden Ring > Manage > Browse local files.
2. Open the `Game` folder. You should see `eldenring.exe` there.
3. Unzip and copy everything into that same `Game` folder.

Normal (gracenet-player.zip):

```
ELDEN RING
└── Game
    ├── eldenring.exe
    ├── gracenet_client.dll    <- new
    ├── gracenet.toml          <- new
    └── gracenet.me3           <- new
```

Seamless (gracenet-seamless.zip). The `SeamlessCoop` folder must already be there:

```
ELDEN RING
└── Game
    ├── eldenring.exe
    ├── SeamlessCoop\
    ├── GraceNet\              <- new folder
    │   ├── gracenet_client.dll
    │   ├── gracenet.toml
    │   └── mods\              <- optional extra DLL mods
    └── gracenet_launcher.exe  <- new
```

Put them right next to `eldenring.exe`, not inside any other folder.
Extra mods: put a mod's `.dll` (or its whole folder) into `GraceNet\mods`; the launcher loads every `.dll` in there.

Updating from the old me3 Seamless version: delete `gracenet_client.dll`, `gracenet.toml` and `seamless-gracenet.me3` from the `Game` folder.

## Play

1. Open Steam first.
2. Double-click `gracenet.me3` (normal) or `gracenet_launcher.exe` (Seamless).

Don't start the game with Steam's Play button or `ersc_launcher.exe`.
Seamless players: everyone in your group needs the same Seamless version and password, as usual.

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
Build the launcher the same way from the `launcher` folder.

## License

See `LICENSE-NON-AI`.
