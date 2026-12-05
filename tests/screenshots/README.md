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
