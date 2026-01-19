use nalgebra::Vector3;

use crate::orbital::OrbitalState;

pub fn step<F>(t: f64, s: OrbitalState, dt: f64, accel: F) -> OrbitalState
where
    F: Fn(f64, OrbitalState) -> Vector3<f64>,
{
    let a1 = accel(t, s);
    let s2 = OrbitalState {
        r: s.r + s.v * (dt * 0.5),
        v: s.v + a1 * (dt * 0.5),
        t: t + dt * 0.5,
    };

    let a2 = accel(t + dt * 0.5, s2);
    let s3 = OrbitalState {
        r: s.r + s.v * (dt * 0.5) + a1 * (dt * dt * 0.125),
        v: s.v + a2 * (dt * 0.5),
        t: t + dt * 0.5,
    };

    let a3 = accel(t + dt * 0.5, s3);
    let s4 = OrbitalState {
        r: s.r + s.v * dt + a2 * (dt * dt * 0.5),
        v: s.v + a3 * dt,
        t: t + dt,
    };

    let a4 = accel(t + dt, s4);

    let v_next = s.v + (a1 + a2 * 2.0 + a3 * 2.0 + a4) * (dt / 6.0);
    let r_next = s.r + v_next * dt;

    OrbitalState {
        r: r_next,
        v: v_next,
        t: t + dt,
    }
}

