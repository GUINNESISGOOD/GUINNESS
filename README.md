# Guinness Launcher v0.1

**Guinness Launcher** is a community build of [Whiskey](https://github.com/nerofrizzy/Whiskey) v0.1.1 (based on [VODKA v0.7.0](https://github.com/skuza-oss/vodka)) for NVIDIA RTX PCs. It focuses on smoother driving, stable VRAM use and fewer visual glitches.

## What's different from Whiskey v0.1.1

- **VRAM stays under control**: streaming pressure now starts at ~88% of your VRAM budget instead of 100%, so a 16 GB card no longer fills up and stutters. Idle texture/tile heaps are trimmed faster and old DLSS features are released before new ones. Tune with `LARP_STREAM_PRESSURE_MARGIN_PCT` (default `12`, `0` = original behaviour).
- **Less pop-in while driving**: nearby objects and textures load earlier while you drive, as long as there is VRAM headroom. When memory gets tight, VRAM stability wins.
- **Stable door textures**: textures no longer flip between sharpness levels every frame.
- **No flicker at the bottom edge**: fixed edge sampling on the HUD plane and a 1-pixel borderless mismatch.
- **6x DLSS frame generation** option in the in-game menu (F10).
- **DirectStorage workers capped** on CPUs with many cores, and slow title threads are raised in priority.
- **Missing pipelines can be compiled from the menu** using all CPU threads.
- **Build label** (commit and date) shown in the F9 overlay, in the launcher and at the top of the log.
- **Own identity**: the build is called Guinness Launcher and the engine is `guinness.exe`. It has its own app identifier and its own folders for logs, data (saves and settings) and shader cache, separate from other installs. The launcher starts empty; old saves can be copied over once. The Whiskey auto-updater is turned off, so your build is never overwritten.
- **The launcher always starts the `guinness.exe` next to it.**

## Install

1. Download `GuinnessLauncher-v0.1-win64.zip` from [Releases](../../releases)
2. Unzip it anywhere (or into `C:\Games\Guinness`)
3. Start `guinness-launcher.exe`

You need your own Xbox Series game files. NVIDIA RTX recommended.

## Credits

All credit for the foundation goes to [Skuza & VODKA](https://github.com/skuza-oss/vodka) and [frizzynero & Whiskey](https://github.com/nerofrizzy/Whiskey). Licensed under GPL-3.0, source code included in this repo.
