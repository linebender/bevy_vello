# Screenshot tests

Run `cargo run --locked -p screenshots -- --all --export-dir target/screenshots` with a Metal or Vulkan adapter available. Replace `--all` with a case name such as `scene` to check one image. The runner prints progress for each case and writes the generated images to the requested directory. The references come from CI's Mesa lavapipe software Vulkan driver on Ubuntu. Other drivers can produce small differences along antialiased edges. Each case renders a 256 × 256 offscreen image. The Lottie playhead stays at frame zero.

The check compares RGB channels with the reference images in `references/`. A change greater than one level in any channel fails the case. Inspect `target/screenshots/` locally or download the `screenshot-diffs` artifact from a failed CI run. White pixels in a diff mark changes above the tolerance.

For an intentional rendering change, visually review the actual PNG from CI, copy it over the corresponding reference, and commit it with the change.
