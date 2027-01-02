# Rendering benchmarks

Run the benchmark on a desktop with a working graphics adapter. Keep the benchmark window visible and let the process exit on its own.

```sh
cargo run --locked --release -p render_bench -- benchmarks/website/results.json
python3 -m http.server --directory benchmarks/website 8000
```

Open http://localhost:8000 and choose a workload. Download samples to inspect each trial. The report records the adapter, graphics backend, architecture, OS family, physical pixel dimensions and requested presentation mode. The four setups exercise the world-space bevy_vello API on a 960 × 600 grid.

| Workload | One visible entity |
| --- | --- |
| Text | A distinct, stationary 10 px label using the bundled font. The string stays unchanged after setup. |
| SVG | One handle to the parsed Ghostscript tiger from the examples, scaled to 52 px. |
| Lottie | One player for the shared animated tiger from the examples, scaled to 52 px. |
| Scene | One scene cleared and filled with a 52 px rounded rectangle each update. The corner radius varies with time. |

Each workload runs with 1, 16, 64 and 128 entities. Every trial gets two seconds of warm-up before collecting 90 consecutive real-time Bevy update intervals. The runner repeats the sweep three times, rotating the order of the four workloads between passes. The chart shows the median of the three trial medians alongside the median of the three nearest-rank 95th percentiles. All rows in a view share one scale. Samples in the JSON are sorted within each trial.

Frame intervals include Bevy scheduling, render submission and any presentation or GPU backpressure. The event loop runs continuously even if window focus changes. AutoNoVsync requests uncapped presentation, subject to backend and compositor support. Asset parsing and initial layout happen during setup and warm-up. The pictures differ in path complexity, animation and pixel coverage. Compare scaling within each workload. Use GPU timestamps or a profiler to attribute time to an individual rendering stage.

The dashboard adapts the [halo_api benchmark viewer](https://nuzzles.github.io/halo_api/). Its MIT notice is in website/LICENSE-MIT.

## Recorded run

The checked-in dataset was collected from revision `591d977b1face70b65c73d2e28500a6ea0418564` with Rust 1.98.1 in the release profile on an Apple M1 Max, macOS 26.7.1, Metal. It is a local workstation sample. Display scheduling and other applications can affect the interval distribution.
