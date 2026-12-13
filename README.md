# Guinness 🍺

**Guinness Launcher** — a community build of [Whiskey](https://github.com/nerofrizzy/Whiskey) (based on [VODKA v0.7.0](https://github.com/skuza-oss/vodka)) for NVIDIA RTX PCs, focused on smoother driving, stable VRAM and fewer visual glitches.

## What's different from Whiskey v0.1.1

- **VRAM stays under control** — streaming pressure now starts at ~88% of your VRAM budget instead of 100%, so the game no longer fills all 16 GB and stutters. Idle texture/tile heaps are trimmed faster and old DLSS features are released before new ones. Tune with `LARP_STREAM_PRESSURE_MARGIN_PCT` (default `12`, `0` = original behaviour).
- **Less pop-in while driving** — nearby objects and textures load earlier while you drive, as long as there's VRAM headroom. When memory gets tight, VRAM stability wins.
- **Stable door textures** — no more textures flipping between sharpness levels every frame.
- **No flicker at the bottom edge** — fixed edge sampling on the HUD plane and a 1-pixel borderless mismatch.
- **Guinness Launcher** — own name, own build label, auto-updater pointing to Whiskey disabled so your build never gets overwritten.

Your existing saves and settings keep working — nothing to move.

## Install

1. Download `GuinnessLauncher-win64.zip` from [Releases](../../releases)
2. Unzip anywhere
3. Start `guinness-launcher.exe`

Uses your own Xbox Series game files. NVIDIA RTX recommended.

## Credits

All credit for the foundation goes to [Skuza & VODKA](https://github.com/skuza-oss/vodka) and [frizzynero & Whiskey](https://github.com/nerofrizzy/Whiskey). Licensed under GPL-3.0, source code included in this repo.