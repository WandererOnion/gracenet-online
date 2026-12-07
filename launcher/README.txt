SEAMLESS CO-OP + GRACENET ADD-ON (upstream 0.2.0)
====================================================

The launcher starts Elden Ring directly, then injects Seamless Co-op first
and GraceNet second. Steam must already be running. ME3 is not required for
this launcher route.

INSTALL
-------
1. Open the ELDEN RING\\Game folder containing eldenring.exe.
2. Extract the package there. The default layout is:

     Game
     ├── eldenring.exe
     ├── SeamlessCoop\\
     │   └── ersc.dll
     ├── gracenet_launcher.exe
     ├── gracenet_launcher.toml
     └── GraceNet\\
         ├── gracenet_client.dll
         ├── gracenet_client.toml
         └── mods\\

3. Open gracenet_launcher.toml. The default is:

     plugin_dir = 'GraceNet'

   The selected folder must contain gracenet_client.dll and
   gracenet_client.toml. You may move the complete GraceNet folder anywhere
   and put its absolute path in this file, for example:

     plugin_dir = 'D:/GameMods/GraceNet'

   A single-quoted Windows path such as
   'D:\\GameMods\\GraceNet' also works. Relative paths start from Game.

4. Open Steam, then double-click gracenet_launcher.exe.

The launcher loads extra DLL mods from <plugin_dir>\\mods and its immediate
subfolders, after GraceNet. It does not load ME3/ModEngine asset mods.

ME3 ALTERNATIVE
---------------
The repository also includes seamless-gracenet.me3 for users who need ME3
to manage their other mods. Set its second [[natives]] path to the absolute
path of gracenet_client.dll when using an external plugin directory.

Use either the launcher or the ME3 profile, never both at once.

CONFIGURATION
-------------
The client config is gracenet_client.toml beside the DLL. Older gracenet.toml
files are still accepted as a fallback. Set enable_logging = false to stop
GraceNet's log file and diagnostic panic/exception hooks. The default is true.

The appraise hook stores bloodmessage appraisal keys in
gracenet-rated.txt beside the DLL. This file is separate from game saves.
