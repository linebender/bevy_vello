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

CI generates screenshots with Mesa’s lavapipe driver on Ubuntu and compares the PNG files with `references/` using `diff -qr`. Local renderers can produce different pixels.
