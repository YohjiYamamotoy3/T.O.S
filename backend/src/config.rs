pub const SERVER_ADDR: &str = "127.0.0.1:8080";

pub const DEFAULT_DT: f64 = 10.0;
pub const DEFAULT_TIME_SCALE: f64 = 60.0;

pub mod constants {
    pub const MU_EARTH: f64 = 3.986_004_418e14;
    pub const EARTH_RADIUS: f64 = 6_378_137.0;
    pub const EARTH_ROT_RATE: f64 = 7.292_115e-5;

    pub const J2: f64 = 1.082_626_68e-3;
    pub const J3: f64 = -2.532_656e-6;
    pub const J4: f64 = -1.619_621e-6;

    pub const RHO0: f64 = 1.225;
    pub const H_SCALE: f64 = 8_400.0;

    pub const SOLAR_PRESSURE: f64 = 4.56e-6;
}

