# Guinness v0.2.4

This release targets shimmer on road surfaces and lower-screen distortion during frame generation. Render resolution and the selected sharpening strength are unchanged.

Download **GuinnessLauncher-v0.2.4-win64.zip** and extract the complete package.

## Changes by commit

### b380b55 - Frame generation inputs

- Read the current layout of each depth and motion-vector subresource. Transition it for copying where required and restore its previous layout afterward.
- Skip incomplete frame inputs when a layout cannot be resolved. Use the current camera for both transforms when DLSS-G resets its history.
- Adapted from [VODKA v0.7.3](https://github.com/skuza-oss/vodka/releases/tag/v0.7.3).

### c755eaf - Surface filtering

- In auto-soft mode, apply only the missing part of the upscaling bias to samplers that already request a negative mip bias. Explicit numeric offsets remain additive.
- Select anisotropic filtering for eligible trilinear samplers even when their maximum anisotropy field already reads 16.

### d6f934a - Sharpening

- Keep RCAS and CAS output within the color range of the center pixel and its four nearest neighbors to limit bright and dark overshoot on moving surfaces.

## Validation

Build only. In-game image quality, frame generation and performance remain unverified. No FPS gain is claimed.
