# Guinness Launcher

## 0.2.0

- Make mip uploads ahead of the frame and cap how many a frame records.
- Pack small buffer copies into shared slabs so they are not each rounded up to 64 KB.
- Restore the full upscaler mip bias and a light sharpen after DLSS.

## 0.1.2

- Stay inside 90% of the DXGI budget by reclaiming off-screen copies and empty heap space, without lowering draw distance or nearby mips while there is room.
- Keep the previous complete texture when a partial update fails, and pair single-wave particle shaders on 32-lane GPUs (VODKA 0.7.1).

## 0.1.1

- Hold draw distance at 1.25, stream nearby textures on the finest mip, and keep the VRAM target at 90% of the DXGI budget so the card does not trim and reload every frame.
- Update the nearest sun-shadow cascades every frame, soften the shadow filter, and fix square patches of sunlight.
- Aim for 55 fps by easing back only far draw distance and far shadow updates.
- Pick the sharpest DLSS preset the installed DLL supports, and update the launcher from GitHub.

## 0.1.0

- Fixed flickering black squares on sunlit railings, docks and foliage by preserving the shadow flags for each tile.
- Updated the engine to the VODKA v0.7.0 foundation while retaining Whiskey’s launcher and signed updates.
- Kept translated shaders available on disk write failures, corrected masked pipeline fallback and expanded pipeline preloading.
- Added a link to [Spotify Radio v2.0.1](https://github.com/alexguale0508/LARP-SpotifyRadio/releases/tag/v2.0.1) in PC Setup. This optional add-on is distributed separately.

## 0.1.0

- Verify new releases against the publisher key and archive checksum before installation.
- First Whiskey preview for Windows x64 with the Bourbon launcher and @frizzynero creator credit.
- Includes the native UHD lighting dispatch correction, shader replacement set and hardware ray tracing support from the playtested renderer.
- The release ships source and a separate archive of performance research. Frame drops in gunfights and texture flicker near trees remain open.

Earlier version numbers belong to the upstream project. See the historical changelog in the research archive.
