use nalgebra::Vector3;

use crate::config::constants;
use crate::orbital::{Elements, OrbitalState};

#[derive(Debug, Clone)]
pub struct OrbitalModel {
    pub j2: bool,
    pub drag: bool,
    pub srp: bool,
    pub mass_kg: f64,
    pub area_m2: f64,
    pub cd: f64,
    pub cr: f64,
}

impl Default for OrbitalModel {
    fn default() -> Self {
        Self {
            j2: true,
            drag: true,
            srp: true,
            mass_kg: 1000.0,
            area_m2: 10.0,
            cd: 2.2,
            cr: 1.3,
        }
    }
}

impl OrbitalModel {
    pub fn accel(&self, t: f64, s: OrbitalState) -> Vector3<f64> {
        let r = s.r;
        let v = s.v;
        let rmag = r.norm();

        let mut a = -constants::MU_EARTH * r / (rmag * rmag * rmag);

        if self.j2 {
            a += self.accel_j2(r);
        }
        if self.drag {
            a += self.accel_drag(r, v);
        }
        if self.srp {
            a += self.accel_srp(t);
        }

        a
    }

    fn accel_j2(&self, r: Vector3<f64>) -> Vector3<f64> {
        let rmag = r.norm();
        let (x, y, z) = (r.x, r.y, r.z);
        let zhat = z / rmag;
        let z2 = zhat * zhat;

        let f = 3.0
            * constants::MU_EARTH
            * constants::J2
            * constants::EARTH_RADIUS.powi(2)
            / (2.0 * rmag.powi(5));

        Vector3::new(
            f * (5.0 * x * z2 - x),
            f * (5.0 * y * z2 - y),
            f * (5.0 * z * z2 - 3.0 * z),
        )
    }

    fn accel_drag(&self, r: Vector3<f64>, v: Vector3<f64>) -> Vector3<f64> {
        let alt = r.norm() - constants::EARTH_RADIUS;
        if alt < 0.0 {
            return Vector3::zeros();
        }

        let rho = constants::RHO0 * (-alt / constants::H_SCALE).exp();

        let omega = Vector3::new(0.0, 0.0, constants::EARTH_ROT_RATE);
        let v_atm = omega.cross(&r);
        let v_rel = v - v_atm;
        let speed = v_rel.norm();
        if speed < 1e-6 {
            return Vector3::zeros();
        }

        let q = 0.5 * rho * speed * speed;
        let f = q * self.cd * self.area_m2;
        -f * v_rel / (speed * self.mass_kg)
    }

    fn accel_srp(&self, _t: f64) -> Vector3<f64> {
        // toy sun direction
        let sun = Vector3::new(1.0, 0.0, 0.0);
        let f = constants::SOLAR_PRESSURE * self.area_m2 * self.cr;
        f * sun / self.mass_kg
    }

    pub fn elements(&self, r: Vector3<f64>, v: Vector3<f64>) -> Elements {
        let rmag = r.norm();
        let vmag = v.norm();

        let energy = 0.5 * vmag * vmag - constants::MU_EARTH / rmag;
        let a = if energy >= 0.0 {
            f64::INFINITY
        } else {
            -constants::MU_EARTH / (2.0 * energy)
        };

        let h = r.cross(&v);
        let hmag = h.norm();

        let evec = ((vmag * vmag - constants::MU_EARTH / rmag) * r - r.dot(&v) * v) / constants::MU_EARTH;
        let e = evec.norm();

        let i = (h.z / hmag).acos();

        let n = Vector3::new(0.0, 0.0, 1.0).cross(&h);
        let nmag = n.norm();
        let raan = if nmag < 1e-10 {
            0.0
        } else {
            let mut ang = (n.x / nmag).acos();
            if n.y < 0.0 {
                ang = 2.0 * std::f64::consts::PI - ang;
            }
            ang
        };

        let argp = if nmag < 1e-10 || e < 1e-10 {
            0.0
        } else {
            let mut ang = (n.dot(&evec) / (nmag * e)).acos();
            if evec.z < 0.0 {
                ang = 2.0 * std::f64::consts::PI - ang;
            }
            ang
        };

        let nu = if e < 1e-10 {
            0.0
        } else {
            let mut ang = (evec.dot(&r) / (e * rmag)).acos();
            if r.dot(&v) < 0.0 {
                ang = 2.0 * std::f64::consts::PI - ang;
            }
            ang
        };

        let mean_motion = if a.is_finite() && a > 0.0 {
            (constants::MU_EARTH / (a * a * a)).sqrt()
        } else {
            0.0
        };

        Elements {
            a,
            e,
            i,
            raan,
            argp,
            nu,
            period: if mean_motion > 0.0 {
                2.0 * std::f64::consts::PI / mean_motion
            } else {
                f64::INFINITY
            },
            altitude: rmag - constants::EARTH_RADIUS,
        }
    }
}

