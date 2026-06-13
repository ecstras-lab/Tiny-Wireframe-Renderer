use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::base::Coord;

// Returns a tuple of (Vertices, Faces)
#[allow(unused)]
pub fn load_obj(filepath: &str) -> (Vec<Coord>, Vec<Vec<usize>>) {
    let file = File::open(filepath).expect("Failed to open OBJ file");
    let reader = BufReader::new(file);

    let mut vertices: Vec<Coord> = Vec::new();
    let mut faces: Vec<Vec<usize>> = Vec::new();

    // Variables to track the bounding box of the model
    let mut min_x = f32::MAX; let mut max_x = f32::MIN;
    let mut min_y = f32::MAX; let mut max_y = f32::MIN;
    let mut min_z = f32::MAX; let mut max_z = f32::MIN;

    for line in reader.lines() {
        let line = line.unwrap();
        let tokens: Vec<&str> = line.split_whitespace().collect();

        if tokens.is_empty() { continue; }

        match tokens[0] {
            "v" => {
                let x: f32 = tokens[1].parse().unwrap();
                let y: f32 = tokens[2].parse().unwrap();
                let z: f32 = tokens[3].parse().unwrap();
                
                // Update our bounding box limits
                min_x = min_x.min(x); max_x = max_x.max(x);
                min_y = min_y.min(y); max_y = max_y.max(y);
                min_z = min_z.min(z); max_z = max_z.max(z);

                vertices.push(Coord::new(x, y, z));
            }
            "f" => {
                let mut face_indices: Vec<usize> = Vec::new();
                for token in &tokens[1..] {
                    let index_str = token.split('/').next().unwrap();
                    let index: usize = index_str.parse().unwrap();
                    face_indices.push(index - 1); 
                }
                faces.push(face_indices);
            }
            _ => {} 
        }
    }

    // Calculate the exact center of the bounding box
    let center_x = (min_x + max_x) / 2.0;
    let center_y = (min_y + max_y) / 2.0;
    let center_z = (min_z + max_z) / 2.0;

    // Shift all vertices so the model's absolute center is exactly at (0, 0, 0)
    for v in &mut vertices {
        v.x -= center_x;
        v.y -= center_y;
        v.z -= center_z;
    }

    (vertices, faces)
}