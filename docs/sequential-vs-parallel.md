# Sequential versus parallel enemy processing (issue #46)

Base commit: e2c34709a8679845c512fafdeeaeeb09406323b6
CPU: Intel(R) Core(TM) Ultra 9 386H
OS: Microsoft Windows 11 Home
Rust: rustc 1.100.1 (20ddd0171 2026-11-25)
Rayon worker threads: 16

Complete release unit suite: unmodified main 126 passed, 0 failed, 0 ignored; candidate 126 passed, 0 failed, 1 ignored. No new failures; benchmark is the extra ignored test.

## Comparison

The sequential path uses `iter_mut()` and the native parallel path uses Rayon `par_iter_mut()`. Both execute the same combat step, create per-enemy output buffers, and reduce results in order. Each workload was measured in release mode using 12 paired samples of 30 updates per mode, with warmup and alternating execution order. The test checks matching final enemy positions and aggregate shot/damage outputs.

| Enemies | Sequential median (ms) | Parallel median (ms) | Speedup (x) | Time reduction (%) | Faster mode |
| ---: | ---: | ---: | ---: | ---: | --- |
| 100 | 0.363953333 | 0.427216667 | 0.852 | -17.38 | Sequential |
| 250 | 1.338701667 | 1.045935000 | 1.280 | 21.87 | Parallel |
| 500 | 2.909890000 | 1.921828333 | 1.514 | 33.96 | Parallel |
| 1000 | 4.826961667 | 2.442568333 | 1.976 | 49.40 | Parallel |
| 2000 | 10.253956667 | 3.882253333 | 2.641 | 62.14 | Parallel |

## Interpretation

The first tested workload where the parallel median was lower was 250 enemies. This is an observed point, not proof of a universal crossover threshold.
The highest observed speedup ratio was 2.641x at 2000 enemies.
Sequential processing was at least as fast at: 100 enemies.

Rayon distributes independent enemy work across native CPU workers, but scheduling, synchronization and result collection add overhead. Parallelism can therefore help larger workloads without necessarily helping small ones. WebAssembly currently uses the sequential path; this benchmark does not measure a browser build. The results are specific to this machine and workload, and do not establish total game FPS or statistical significance.

See [benchmark methodology and results](enemy-processing-benchmark.md), [raw paired samples](enemy-processing-samples.csv) and [summary with p95](enemy-processing-summary.csv).
