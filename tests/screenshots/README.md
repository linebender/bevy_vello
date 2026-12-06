# Screenshot tests

This folder contains the screenshot tests for `bevy_vello` and their reference images.

## Usage

Run from the repository root to export PNG files.

```shell
# Generate all screenshots
cargo run -p screenshots -- --all --export-dir target/screenshots

# Generate one screenshot
cargo run -p screenshots -- scene --export-dir target/screenshots
```

The `camera-image` case draws a static BGRA image in the HUD and samples a solid-color offscreen camera in the world. Both panels flip every frame and the display camera zooms. The captured image stays fixed when camera order, UI routing, and image updates are correct.

## Troubleshooting

**Local screenshots differ from the references.** CI renders with Mesa’s lavapipe software Vulkan driver on Ubuntu 24.04. Other renderers, including Metal on macOS, can produce slightly different pixels. To reproduce the CI render, use the Ubuntu setup in the [screenshot job](../../.github/workflows/ci.yml).

**CI reports a difference.** CI allows a difference of one level per 8-bit RGB channel to account for rounding. A larger change in even one pixel fails the comparison. The job log lists changed, missing, and extra files. Download the `generated-screenshots` artifact from the failed run to inspect the captures alongside `references/`.
