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

The `camera-image` case captures both cameras in one frame. The producer and consumer flip together each frame. Their transforms cancel when the live texture is current. The reference also covers a translucent Oklab layer, uncullable geometry, and native and Bevy image brushes in the HUD.

## Troubleshooting

**Local screenshots differ from the references.** CI renders with Mesa’s lavapipe software Vulkan driver on Ubuntu 24.04. Other renderers, including Metal on macOS, can produce slightly different pixels. To reproduce the CI render, use the Ubuntu setup in the [screenshot job](../../.github/workflows/ci.yml).

**CI reports a difference.** CI allows a difference of one level per 8-bit RGB channel to account for rounding. A larger change in even one pixel fails the comparison. The job log lists changed, missing, and extra files. Download the `generated-screenshots` artifact from the failed run to inspect the captures alongside `references/`.
