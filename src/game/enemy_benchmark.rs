//! Native release-mode comparison of the merged enemy update kernel.
use super::*;
use std::{hint::black_box, time::Instant};

const FRAMES: usize = 30;
const SAMPLES: usize = 12;
const PLAYER: Vec2 = Vec2::new(1600.0, 1200.0);

fn make_enemies(count: usize) -> Vec<Box<dyn Enemy>> {
    let stage = crate::game::stage::Stage::Campus;
    (0..count)
        .map(|i| {
            let kind = stage.regular(10, i);
            let (health, speed) = kind.stats();
            let angle = i as f32 * 2.399963;
            let radius = 420.0 + (i % 120) as f32 * 3.0;
            let pos = PLAYER + vec2(angle.cos(), angle.sin()) * radius;
            let mut enemy = WaveEnemy::new(kind, pos, health, speed);
            enemy.identity = i + 1;
            Box::new(enemy) as Box<dyn Enemy>
        })
        .collect()
}

// Same per-enemy combat call, local buffers and ordered reduction as PR #82.
// Old hostile-shot advancement, spawning, rendering and audio are deliberately excluded.
fn sample(
    count: usize,
    parallel: bool,
    scenery: &[crate::game::environment::Scenery],
) -> (f64, Vec<Vec2>, usize, u64) {
    let mut enemies = make_enemies(count);
    let mut total_shots = 0;
    let mut total_damage = 0u64;
    let start = Instant::now();
    for _ in 0..FRAMES {
        let update = |enemy: &mut Box<dyn Enemy>| {
            let mut hit = None;
            let mut shots = Vec::new();
            enemy.combat_step(PLAYER, 1.0 / 60.0, scenery, &mut shots, &mut hit);
            (hit, shots)
        };
        let results: Vec<(Option<EnemyHit>, Vec<HostileShot>)> = if parallel {
            enemies.par_iter_mut().map(update).collect()
        } else {
            enemies.iter_mut().map(update).collect()
        };
        let mut combined_hit = None;
        let mut combined_shots = Vec::new();
        for (hit, shots) in results {
            for shot in shots {
                if combined_shots.len() < MAX_SHOTS {
                    combined_shots.push(shot);
                }
            }
            if let Some(hit) = hit {
                record_hit(&mut combined_hit, hit);
            }
        }
        total_shots += combined_shots.len();
        total_damage += combined_hit.map_or(0, |hit| u64::from(hit.damage));
        black_box(&combined_shots);
        black_box(&combined_hit);
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / FRAMES as f64;
    let positions = enemies.iter().map(|e| e.position()).collect();
    (ms, positions, total_shots, total_damage)
}

fn percentile(values: &mut [f64], p: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    if p == 0.50 && values.len() % 2 == 0 {
        return (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0;
    }
    values[((p * values.len() as f64).ceil() as usize).max(1) - 1]
}

#[test]
#[ignore = "manual release-mode performance benchmark"]
fn benchmark_enemy_processing() {
    let scenery = crate::game::stage::Stage::Campus.obstacles();
    println!("PALOUSE_BENCH_THREADS,{}", rayon::current_num_threads());
    for count in [100, 250, 500, 1000, 2000] {
        // Warm both paths; alternate order to reduce thermal/order bias.
        black_box(sample(count, false, &scenery));
        black_box(sample(count, true, &scenery));
        let mut seq = Vec::new();
        let mut par = Vec::new();
        for i in 0..SAMPLES {
            let (a, b) = if i % 2 == 0 {
                (
                    sample(count, false, &scenery),
                    sample(count, true, &scenery),
                )
            } else {
                let b = sample(count, true, &scenery);
                let a = sample(count, false, &scenery);
                (a, b)
            };
            assert_eq!(a.1.len(), b.1.len());
            for (x, y) in a.1.iter().zip(&b.1) {
                assert!((*x - *y).length_squared() < 0.0001, "position mismatch");
            }
            assert_eq!((a.2, a.3), (b.2, b.3), "aggregate output mismatch");
            seq.push(a.0);
            par.push(b.0);
            println!("PALOUSE_BENCH_SAMPLE,{count},{i},{:.9},{:.9}", a.0, b.0);
        }
        let s50 = percentile(&mut seq, 0.50);
        let p50 = percentile(&mut par, 0.50);
        let s95 = percentile(&mut seq, 0.95);
        let p95 = percentile(&mut par, 0.95);
        println!(
            "PALOUSE_BENCH_RESULT,{count},{s50:.9},{p50:.9},{s95:.9},{p95:.9},{:.9}",
            s50 / p50
        );
    }
}
