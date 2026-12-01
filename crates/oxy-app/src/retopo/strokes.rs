use super::{CLICK_PT, Editor, RetopoMode, Vec2, Vec3, strip::spaced_points};
use crate::editor::JobResult;
use oxy_mesh::{
    Mesh,
    retopo::{Cage, corners},
};

pub struct StrokeSample {
    point: Vec3,
    normal: Vec3,
}

impl Editor {
    pub(super) fn retopo_draw_stroke(&mut self, path: Vec<Vec2>, background: bool) {
        let Some(r) = self.retopo.as_ref().filter(|r| r.mode == RetopoMode::Strokes) else { return };
        let path: Vec<_> = path.into_iter().map(|point| self.canvas_local(point)).collect();
        let minimum = CLICK_PT * self.pixels_per_point.max(0.5);
        let Some(stations) = spaced_points(&path, minimum, |_| r.stroke_segments) else {
            self.status = "Retopology: drag along the sculpt to place a boundary".into();
            return;
        };
        let Some(mesh) = self.snapping_surface() else { return };
        let (surface, generation, revision) = (r.surface, r.generation, self.history.revision());
        let camera = self.camera;
        let canvas = self.canvas_size();
        let project = move |mesh: &Mesh| project_stroke(mesh, &camera, canvas, &stations);
        if background && mesh.triangle_count() > 100_000 {
            let mesh = mesh.clone();
            self.start_job("Project retopology stroke".into(), Vec::new(), move || {
                Ok(JobResult::RetopoStroke { surface, generation, revision, samples: project(&mesh) })
            });
        } else {
            self.status = self.retopo_finish_stroke(surface, generation, revision, project(mesh));
        }
    }

    pub(crate) fn retopo_finish_stroke(
        &mut self,
        surface: u64,
        generation: u64,
        revision: u64,
        samples: Option<Vec<StrokeSample>>,
    ) -> String {
        let mode = RetopoMode::Strokes;
        let Some(r) = self.retopo.as_ref() else { return "Retopology was closed".into() };
        if r.mode != mode || r.surface != surface || r.generation != generation || self.history.revision() != revision {
            return "Stroke cancelled because the retopology changed".into();
        }
        let Some(mut samples) = samples else { return "Part of the stroke missed the visible surface".into() };
        if samples.len() != r.stroke_segments + 1 {
            return "Stroke cancelled because the segment count changed".into();
        }
        let Some(prior) = r.guide.as_ref().filter(|g| g.matches(mode, samples.len(), generation, revision)) else {
            self.retopo_set_guide(mode, samples.into_iter().map(|s| s.point).collect(), false);
            return "Boundary placed. Draw the next stroke to bridge it.".into();
        };
        let distance = |(p, s): (&Vec3, &StrokeSample)| p.distance_squared(s.point);
        let forward: f32 = prior.points.iter().zip(&samples).map(distance).sum();
        let reverse: f32 = prior.points.iter().zip(samples.iter().rev()).map(distance).sum();
        if reverse < forward {
            samples.reverse();
        }
        let points = prior.points.clone();
        let attached = prior.attached;
        if !self.retopo_edit("Retopo: bridge strokes", |_, cage| bridge(cage, &points, attached, &samples)) {
            return "Could not bridge these strokes. Draw a line beside the last boundary.".into();
        }
        let segments = samples.len() - 1;
        self.retopo_set_guide(mode, samples.into_iter().map(|s| s.point).collect(), true);
        format!("Bridged the strokes with {segments} quads")
    }
}

fn project_stroke(mesh: &Mesh, camera: &oxy_render::Camera, canvas: Vec2, path: &[Vec2]) -> Option<Vec<StrokeSample>> {
    let hit = |screen| {
        let (origin, dir) = camera.ray(screen, canvas);
        mesh.raycast(origin, dir)
    };
    let points = path.iter().map(|&p| hit(p).map(|h| StrokeSample { point: h.point, normal: h.normal }));
    let points: Vec<_> = points.collect::<Option<_>>()?;
    path.windows(2).all(|seg| hit(seg[0].lerp(seg[1], 0.5)).is_some()).then_some(points)
}

fn bridge(cage: &mut Cage, prior: &[Vec3], attached: bool, stroke: &[StrokeSample]) -> bool {
    let base: Vec<_> = if attached {
        let Some(vertices) =
            prior.iter().map(|p| cage.positions.iter().position(|q| p == q).map(|i| i as u32)).collect()
        else {
            return false;
        };
        vertices
    } else {
        prior.iter().map(|&p| cage.add_vertex(p)).collect()
    };
    let top: Vec<_> = stroke.iter().map(|s| cage.add_vertex(s.point)).collect();
    for (i, samples) in stroke.windows(2).enumerate() {
        let a = prior[i];
        let b = prior[i + 1];
        let c = samples[0].point;
        let d = samples[1].point;
        let normal = samples[0].normal + samples[1].normal;
        let front = (b - a).cross(d - a).dot(normal);
        let back = (d - a).cross(c - a).dot(normal);
        if front * back <= 0.0 {
            return false;
        }
        let Some(face) = cage.add_face(&[base[i], base[i + 1], top[i + 1], top[i]], normal) else { return false };
        // An extension must agree with both the source normal and the existing edge winding.
        if (corners(&cage.faces[face])[0] == base[i]) != (front > 0.0) {
            return false;
        }
    }
    true
}
