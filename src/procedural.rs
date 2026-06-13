use crate::base::Coord;
use std::f32::consts::PI;

#[allow(unused)]
pub fn generate_torus_knot(
    radius: f32, 
    tube: f32, 
    tubular_segments: usize, 
    radial_segments: usize, 
    p: f32, 
    q: f32
) -> (Vec<Coord>, Vec<Vec<usize>>) {
    let mut vertices = Vec::new();
    let mut faces = Vec::new();

    let calc_pos = |u: f32| -> Coord {
        let cu = f32::cos(p * u);
        let su = f32::sin(p * u);
        let cv = f32::cos(q * u);
        let sv = f32::sin(q * u);
        let r = radius * (2.0 + cv) / 3.0;
        Coord::new(r * cu, r * su, radius * sv / 3.0)
    };

    let mut frames = Vec::new();
    let eps = 0.001;

    for i in 0..tubular_segments {
        let u = (i as f32 / tubular_segments as f32) * 2.0 * PI;
        let pos = calc_pos(u);
        
        let pos_next = calc_pos(u + eps);
        let mut t = Coord::new(
            pos_next.x - pos.x, 
            pos_next.y - pos.y, 
            pos_next.z - pos.z
        );
        let t_len = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
        t.x /= t_len; t.y /= t_len; t.z /= t_len;

        // Improved Torus Knot Generation:
        // Use the exact analytical normal of the torus surface to avoid 
        // the chaotic flipping and twisting of standard Frenet frames!
        let cx = (2.0 * radius / 3.0) * f32::cos(p * u);
        let cy = (2.0 * radius / 3.0) * f32::sin(p * u);
        let cz = 0.0;

        let mut n = Coord::new(
            pos.x - cx,
            pos.y - cy,
            pos.z - cz
        );
        let n_len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
        n.x /= n_len; n.y /= n_len; n.z /= n_len;

        // Binormal is exactly Tangent x Normal
        let mut b = Coord::new(
            t.y * n.z - t.z * n.y,
            t.z * n.x - t.x * n.z,
            t.x * n.y - t.y * n.x,
        );
        let b_len = (b.x * b.x + b.y * b.y + b.z * b.z).sqrt();
        b.x /= b_len; b.y /= b_len; b.z /= b_len;

        frames.push((pos, n, b));
    }

    // Extrude the circles to create vertices
    for i in 0..tubular_segments {
        let (pos, n, b) = frames[i];
        for j in 0..radial_segments {
            let v = (j as f32 / radial_segments as f32) * 2.0 * PI;
            let cx = -tube * f32::cos(v);
            let cy = tube * f32::sin(v);

            vertices.push(Coord::new(
                pos.x + cx * n.x + cy * b.x,
                pos.y + cx * n.y + cy * b.y,
                pos.z + cx * n.z + cy * b.z,
            ));
        }
    }

    // Connect vertices to create quad faces
    for i in 0..tubular_segments {
        for j in 0..radial_segments {
            let next_i = (i + 1) % tubular_segments;
            let next_j = (j + 1) % radial_segments;

            let a = i * radial_segments + j;
            let b = next_i * radial_segments + j;
            let c = next_i * radial_segments + next_j;
            let d = i * radial_segments + next_j;

            faces.push(vec![a, b, c, d]);
        }
    }

    (vertices, faces)
}