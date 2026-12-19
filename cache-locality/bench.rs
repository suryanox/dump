use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Enemy {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    health: f32,
}

struct EnemyPool {
    pos_x: Vec<f32>,
    pos_y: Vec<f32>,
    vel_x: Vec<f32>,
    vel_y: Vec<f32>,
    health: Vec<f32>,
}

fn update_aos(enemies: &mut [Enemy]) {
    for enemy in enemies {
        enemy.pos_x += enemy.vel_x;
        enemy.pos_y += enemy.vel_y;
    }
}

fn update_soa(pool: &mut EnemyPool) {
    for (((px, vx), py), vy) in pool
        .pos_x.iter_mut()
        .zip(&pool.vel_x)
        .zip(pool.pos_y.iter_mut())
        .zip(&pool.vel_y)
    {
        *px += *vx;
        *py += *vy;
    }
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn main() {
    let cases = [
        (1_000usize, 10_000usize),
        (100_000, 500),
        (1_000_000, 50),
        (10_000_000, 10),
    ];

    for (n, iters) in cases {
        let mut aos = vec![
            Enemy { pos_x: 0.0, pos_y: 0.0, vel_x: 1.0, vel_y: 1.0, health: 100.0 };
            n
        ];
        let mut soa = EnemyPool {
            pos_x: vec![0.0; n],
            pos_y: vec![0.0; n],
            vel_x: vec![1.0; n],
            vel_y: vec![1.0; n],
            health: vec![100.0; n],
        };

        let mut t_aos = Vec::new();
        let mut t_soa = Vec::new();
        
        for _ in 0..5 {
            let s = Instant::now();
            for _ in 0..iters {
                update_aos(black_box(&mut aos));
            }
            black_box(&aos);
            t_aos.push(s.elapsed());

            let s = Instant::now();
            for _ in 0..iters {
                update_soa(black_box(&mut soa));
            }
            black_box(&soa.pos_x);
            t_soa.push(s.elapsed());

        }

        println!(
            "N = {:>10} ({} iters) | AoS: {:>10?} | SoA: {:>10?}",
            n, iters, median(t_aos), median(t_soa)
        );
    }
}
