# GraceNet Seamless

Play Seamless Co-op and still see (and leave) messages and bloodstains
on the GraceNet server.

## You need

- Elden Ring, latest version
- Seamless Co-op already installed
- me3 mod launcher: https://github.com/garyttierney/me3

## Download

Go to **Releases**.

## Install

1. In Steam, right-click Elden Ring > Manage > Browse local files.
2. Open the `Game` folder. You should see `eldenring.exe` and the `SeamlessCoop` folder there.
3. Unzip and copy these 3 files into that same `Game` folder:
   - `gracenet_client.dll`
   - `gracenet.toml`
   - `seamless-gracenet.me3`

It should look like this:

```
ELDEN RING
└── Game
    ├── eldenring.exe
    ├── SeamlessCoop\
    ├── gracenet_client.dll    <- new
    ├── gracenet.toml          <- new
    └── seamless-gracenet.me3  <- new
```

Put them right next to `eldenring.exe`, not inside `SeamlessCoop` or any other folder.

## Play

1. Open Steam first.
2. Double-click `seamless-gracenet.me3`.

Don't start the game with `ersc_launcher.exe` or Steam's Play button.
Everyone in your group needs the same Seamless version and password, as usual.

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
