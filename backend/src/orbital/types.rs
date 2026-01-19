use nalgebra::Vector3;

#[derive(Debug, Clone, Copy)]
pub struct OrbitalState {
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
    pub t: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Elements {
    pub a: f64,
    pub e: f64,
    pub i: f64,
    pub raan: f64,
    pub argp: f64,
    pub nu: f64,
    pub period: f64,
    pub altitude: f64,
}

