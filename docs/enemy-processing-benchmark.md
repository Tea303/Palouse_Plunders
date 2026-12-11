# Enemy processing benchmark

Issues #45 and #46. Compare the sequential and Rayon paths of the merged PR #82.

## Method

Run `cargo test --release --locked benchmark_enemy_processing -- --ignored --nocapture --test-threads=1` after installing the benchmark test module. Both paths call the actual `WaveEnemy::combat_step` function with the same deterministic enemy positions, stage-specific enemy mix, campus scenery, stationary player, and 1/60-second simulation step. Both paths allocate per-enemy result buffers and combine them in order, including the projectile cap. The benchmark covers 100, 250, 500, 1,000 and 2,000 synthetic enemies, 30 updates per sample, 12 samples per mode, with warm-up and alternating mode order. Setup is outside the timed region. It checks final enemy positions and aggregate hit/projectile outputs between modes. Each reported sample is the average milliseconds per update; the report summarizes the median and 95th percentile of those samples. Speedup is sequential median divided by parallel median. Values above 1 mean the parallel path was faster.

This isolates the enemy update and reduction kernel, not total game FPS, old projectile movement, spawning, audio, or drawing. The stress workloads may exceed typical gameplay density. Results are specific to the hardware, build and thread count. No performance improvement is presumed.

## Results

- Date: 2026-12-10
- Base commit: e2c34709a8679845c512fafdeeaeeb09406323b6
- CPU: Intel(R) Core(TM) Ultra 9 386H
- OS: Microsoft Windows 11 Home
- Rust: rustc 1.100.1 (20ddd0171 2026-11-25)
- Rayon workers: 16
- Build: release, locked dependencies
- Complete release unit suite: unmodified main 126 passed, 0 failed, 0 ignored; candidate 126 passed, 0 failed, 1 ignored. No new failures; benchmark is the extra ignored test.
- Separate release-mode benchmark passed.

| Enemies | Sequential median (ms) | Parallel median (ms) | Sequential p95 (ms) | Parallel p95 (ms) | Speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 0.363953333 | 0.427216667 | 0.576253333 | 0.569713333 | 0.851917450 |
| 250 | 1.338701667 | 1.045935000 | 1.456466667 | 1.324010000 | 1.279909045 |
| 500 | 2.909890000 | 1.921828333 | 3.483943333 | 2.266366667 | 1.514125871 |
| 1000 | 4.826961667 | 2.442568333 | 5.523986667 | 3.169166667 | 1.976182857 |
| 2000 | 10.253956667 | 3.882253333 | 10.720830000 | 4.462816667 | 2.641238422 |

Raw samples: [CSV](enemy-processing-samples.csv). Summary: [CSV](enemy-processing-summary.csv).

## Interpretation

Parallel execution was faster at these measured enemy counts: 250, 500, 1000, 2000.
Sequential execution was at least as fast at these counts: 100.
These timings measure the enemy update kernel only, not complete game frame rates. Retest on other systems before generalizing. The benchmark compares matched inputs and checks final positions and aggregate outputs.
