# Screenshot tests

This folder contains the screenshot tests for `bevy_vello` and their reference images.

## Usage

Run from the repository root. Screenshots and diffs are written to the export directory.

```shell
# Run all screenshot tests
cargo run -p screenshots -- --all --export-dir target/screenshots

# Run a single case
cargo run -p screenshots -- scene --export-dir target/screenshots
```

CI uses Mesa’s lavapipe Vulkan driver on Ubuntu for the reference images. Other renderers, including Metal on macOS, can produce small pixel differences that fail the comparison.
