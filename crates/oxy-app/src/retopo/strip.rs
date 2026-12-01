use super::{CLICK_PT, Editor, RetopoMode, Vec2, Vec3};
use crate::editor::JobResult;
use oxy_mesh::Mesh;

pub(super) const MAX_PATH_POINTS: usize = 2_048;
const MAX_QUADS: usize = 128;

pub struct StripRow {
    sides: [Vec3; 2],
    normal: Vec3,
}

impl Editor {
    pub(super) fn retopo_draw_strip(&mut self, path: Vec<Vec2>, background: bool) {
        let Some(retopo) = self.retopo.as_ref().filter(|r| r.mode == RetopoMode::Strip) else { return };
        let ppp = self.pixels_per_point.max(0.5);
        let path: Vec<_> = path.into_iter().map(|point| self.canvas_local(point)).collect();
        let width = retopo.strip_width_pt * ppp;
        let Some(stations) = spaced_points(&path, CLICK_PT * ppp, |length| (length / width).round().max(1.0) as usize)
        else {
            self.status = "Retopology: drag a shorter, continuous stroke to draw a strip".into();
            return;
        };
        let Some(mesh) = self.snapping_surface() else { return };
        let (surface, generation, revision) = (retopo.surface, retopo.generation, self.history.revision());
        let camera = self.camera;
        let canvas = self.canvas_size();
        let half_width = retopo.strip_width_pt * ppp * 0.5;
        let project = move |mesh: &Mesh| project_rows(mesh, &camera, canvas, &stations, half_width);

        if background && mesh.triangle_count() > 100_000 {
            let mesh = mesh.clone();
            self.start_job("Project retopology strip".into(), Vec::new(), move || {
                Ok(JobResult::RetopoStrip { surface, generation, revision, rows: project(&mesh) })
            });
        } else {
            let rows = project(mesh);
            self.status = self.retopo_finish_strip(surface, generation, revision, rows);
        }
    }

    pub(crate) fn retopo_finish_strip(
        &mut self,
        surface: u64,
        generation: u64,
        revision: u64,
        rows: Option<Vec<StripRow>>,
    ) -> String {
        if self
            .retopo
            .as_ref()
            .is_none_or(|r| r.mode != RetopoMode::Strip || r.surface != surface || r.generation != generation)
            || self.history.revision() != revision
        {
            return "Strip cancelled because the retopology changed".into();
        }
        let Some(rows) = rows else {
            return "The strip left the visible surface or folded over. Try a narrower strip.".into();
        };
        let count = rows.len() - 1;
        let committed = self.retopo_edit("Retopo: draw quad strip", |_, cage| {
            let vertices: Vec<_> = rows.iter().map(|row| row.sides.map(|p| cage.add_vertex(p))).collect();
            vertices.windows(2).zip(&rows).all(|(pair, row)| {
                let [a, b] = pair[0];
                let [c, d] = pair[1];
                cage.add_face(&[a, b, d, c], row.normal).is_some()
            })
        });
        if committed {
            format!("Retopology: drew {count} quads")
        } else {
            "The stroke did not form a usable quad strip".into()
        }
    }
}

pub(super) fn spaced_points(path: &[Vec2], minimum: f32, segments: impl FnOnce(f32) -> usize) -> Option<Vec<Vec2>> {
    let distances: Vec<_> = path.windows(2).map(|line| line[0].distance(line[1])).collect();
    let total: f32 = distances.iter().sum();
    if !total.is_finite() || total < minimum {
        return None;
    }
    let count = segments(total);
    if !(1..=MAX_QUADS).contains(&count) {
        return None;
    }
    let mut samples = Vec::with_capacity(count + 1);
    let mut edge = 0;
    let mut offset = 0.0;
    samples.push(path[0]);
    for i in 1..count {
        let wanted = total * i as f32 / count as f32;
        while edge + 1 < distances.len() && offset + distances[edge] < wanted {
            offset += distances[edge];
            edge += 1;
        }
        let t = (wanted - offset) / distances[edge];
        samples.push(path[edge].lerp(path[edge + 1], t));
    }
    samples.push(*path.last()?);
    Some(samples)
}

fn project_rows(
    mesh: &Mesh,
    camera: &oxy_render::Camera,
    canvas: Vec2,
    path: &[Vec2],
    half_width: f32,
) -> Option<Vec<StripRow>> {
    let hit = |screen| {
        let (origin, direction) = camera.ray(screen, canvas);
        mesh.raycast(origin, direction)
    };
    let mut rows = Vec::with_capacity(path.len());
    for (i, &center) in path.iter().enumerate() {
        let previous = path[i.saturating_sub(1)];
        let next = path[(i + 1).min(path.len() - 1)];
        let side = (next - previous).try_normalize()?.perp() * half_width;
        let sides = [hit(center + side)?.point, hit(center - side)?.point];
        let normal = hit(center)?.normal;
        rows.push(StripRow { sides, normal });
    }
    for (i, pair) in rows.windows(2).enumerate() {
        let [a, b] = pair[0].sides;
        let [c, d] = pair[1].sides;
        let width = a.distance(b).max(c.distance(d));
        let positive = (b - a).cross(d - a).dot(pair[0].normal);
        let other = (d - a).cross(c - a).dot(pair[0].normal);
        if positive * other <= 0.0
            || a.distance(c).max(b.distance(d)) > width * 3.0
            || hit((path[i] + path[i + 1]) * 0.5).is_none()
        {
            return None;
        }
    }
    Some(rows)
}
