SEAMLESS CO-OP + GRACENET ADD-ON  (version 0.2.0)
=================================================

Play Seamless Co-op and still see (and leave) messages and bloodstains
on the GraceNet server.

You need: Elden Ring (Steam, latest version) and Seamless Co-op installed.
No me3 needed.


INSTALL
-------
1. In Steam: right-click Elden Ring > Manage > Browse local files.
   Open the Game folder. Seamless Co-op must already be there
   (the SeamlessCoop folder).
2. Copy everything from this zip into that Game folder:

     Game
     ├── eldenring.exe
     ├── SeamlessCoop\
     ├── GraceNet\               <- new folder
     │   ├── gracenet_client.dll
     │   ├── gracenet.toml
     │   └── mods\               <- put extra DLL mods here
     └── gracenet_launcher.exe   <- new

   Extra mods: put a mod's .dll (or its whole folder, like FullDrop\)
   into GraceNet\mods. The launcher loads every .dll in there.

3. Open Steam, then double-click gracenet_launcher.exe to play.

Steam's Play button still starts the normal official game. The GraceNet
files only load when you use gracenet_launcher.exe.

Everyone in your Seamless group needs the same Seamless version and
password, as usual.

Updating from the old me3 version: you can delete gracenet_client.dll,
gracenet.toml and seamless-gracenet.me3 from the Game folder.

Note: you never see your own messages on your other characters.
That is normal game behavior. Other players see them fine.
