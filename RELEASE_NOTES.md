# Guinness v0.1.1

A performance and picture update for 3840x2160 with DLSS Quality. The goal is a steadier 55 fps without frame generation, sharper nearby textures, smoother shadows, and a much longer draw distance.

## Picture

- Draw distance defaults to 1.5 and stays there after the game resets it. F10 can set 1.0 to 2.0, and the streamer loads further out to match.
- Vehicles, characters and anything within about 30 m stay on the finest mip. The streamer may upgrade 40 textures a frame, and textures can use about 95% of the VRAM budget.
- The nearest sun-shadow cascades update every frame. Shadow quality defaults to ultra when you have not chosen otherwise, and the square sunlight patches in shadows are fixed.
- DLSS preset defaults to Auto (sharpest): DLSS 4.5 DLLs use preset M for Quality and Balanced, and preset L for Performance. Older DLLs use preset K. You can still pick a letter by hand. F9 shows the preset that is active.

## Speed

- Streamed geometry is stored whole in VRAM on 14 GiB and larger cards, so tile updates do not stall streaming.
- Mip textures are created on a side thread. The 5 second log line reports how long the mip drain took.
- Hot render targets stay resident; upload and readback buffers do not.
- Frames that were already late no longer take an extra Reflex sleep. List translation can use more CPU threads.
- If the base frame rate stays under the target (default 55) for about two seconds, far draw distance steps down toward 1.0 and then the far shadow cascades update less often. Nearby textures, vehicles, characters and near shadows are not reduced. F9 shows the target and the live scale.

## Launcher

- On startup the launcher checks the public GitHub releases. If a newer tag exists, it shows **Update to vX.Y.Z** and the release notes.
- The update checks the zip against SHA256SUMS.txt, unpacks to a temporary folder first, and swaps files with guinness-updater.exe. Settings, saves, logs, cache and webview data are left in place. If the swap fails, the old version keeps running.

Credits stay with Skuza and VODKA, and with Whiskey / frizzynero. GPL-3.0.
