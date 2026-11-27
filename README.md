# GraceNet Seamless Co-op add-on

Play Seamless Co-op and still see (and leave) messages and bloodstains
on a GraceNet server, shared with normal GraceNet players.

GraceNet is a free mod.

## You need

- Elden Ring (Steam, latest version)
- Seamless Co-op installed
- [me3](https://github.com/garyttierney/me3) (mod launcher)

## Install

1. In Steam: right-click Elden Ring > Manage > Browse local files, then open the `Game` folder. Seamless Co-op must already be there (the `SeamlessCoop` folder).
2. Copy these 3 files into that `Game` folder:
   - `gracenet_client.dll`
   - `gracenet.toml` (filled in with your server's address and keys)
   - `seamless-gracenet.me3`
3. Open Steam, then double-click `seamless-gracenet.me3` to play.

Do not start with `ersc_launcher.exe` or Steam's Play button for this.
Everyone in your Seamless group needs the same Seamless version and password, as usual.

You never see your own messages on your other characters. That is normal game behavior.

## If me3 says "Steam needs to be running"

Create `%LOCALAPPDATA%\garyttierney\me3\config\me3.toml` with your own paths:

```toml
steam_dir = 'D:\Steam'

[game.eldenring]
exe = 'D:\Steam\steamapps\common\ELDEN RING\Game\eldenring.exe'
skip_steam_init = true
```

## Build

```
cargo +nightly build --release --target x86_64-pc-windows-msvc
```

The DLL ends up in `target/x86_64-pc-windows-msvc/release/gracenet_client.dll`.

## License

See `LICENSE-NON-AI`.
