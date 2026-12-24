//! CPU-only replay of the Beta stroke_timing path. See docs/TESTING_GUIDE.md.
use glam::Vec3;
use oxy_mesh::primitives;
use oxy_sculpt::{BrushKind, BrushSettings, Stroke, StrokeSample, Symmetry};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

const WARMUP: usize = 5;
const SAMPLES: usize = 48;
const USAGE: &str = "dense_stroke [smoke|1m|10m] [draw|smooth]";

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let divisions = match args.next().as_deref() {
        Some("smoke") => 8,
        Some("1m") | None => 289,
        Some("10m") => 913,
        _ => return Err(USAGE),
    };
    let kind = match args.next().as_deref() {
        Some("draw") | None => BrushKind::Draw,
        Some("smooth") => BrushKind::Smooth,
        _ => return Err(USAGE),
    };
    if args.next().is_some() {
        return Err(USAGE);
    }
    let mut mesh = primitives::quad_sphere(divisions, 1.0);
    mesh.take_dirty();
    let settings = BrushSettings { kind, radius: 0.25, spacing: 0.08, strength: 0.4, ..Default::default() };
    let mut stroke = Stroke::new(settings, Symmetry::default(), false);
    let mut times = Vec::with_capacity(SAMPLES);
    let mut digest = DefaultHasher::new();
    let mut dabs = 0;
    for sample in 0..WARMUP + SAMPLES {
        let t = sample as f32 / (WARMUP + SAMPLES - 1) as f32;
        let origin = Vec3::new(1.3 * t - 0.65, 0.12, 3.0);
        let hit = mesh.raycast(origin, -Vec3::Z).ok_or("stroke missed the mesh")?;
        let input = StrokeSample { position: hit.point, normal: hit.normal, pressure: 0.55 + t * 0.4 };
        let before = stroke.dab_count();
        let start = Instant::now();
        stroke.add_sample(&mut mesh, input, &mut |_, _| {});
        let elapsed = start.elapsed();
        if sample >= WARMUP {
            times.push(elapsed.as_secs_f64() * 1000.0);
            dabs += stroke.dab_count() - before;
        }
        mesh.take_dirty().hash(&mut digest);
    }
    if dabs == 0 {
        return Err("stroke produced no dabs");
    }
    // Check equivalent work outside the timed section, including shading and spatial queries.
    for v in mesh.positions.iter().chain(&mesh.normals) {
        v.to_array().map(f32::to_bits).hash(&mut digest);
    }
    for chunk in &mesh.chunks {
        for v in [chunk.aabb.min, chunk.aabb.max] {
            v.to_array().map(f32::to_bits).hash(&mut digest);
        }
    }
    times.sort_unstable_by(f64::total_cmp);
    let median = (times[(SAMPLES - 1) / 2] + times[SAMPLES / 2]) / 2.0;
    let p95 = times[(SAMPLES * 95).div_ceil(100) - 1];
    println!(
        "{kind:?} {} triangles, {} threads, {SAMPLES} samples, {dabs} dabs, median {median:.3} ms, p95 {p95:.3} ms, digest {:016x}",
        mesh.triangle_count(),
        rayon::current_num_threads(),
        digest.finish()
    );
    Ok(())
}
