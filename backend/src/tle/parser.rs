use nalgebra::Vector3;

#[derive(Debug, Clone)]
pub struct Tle {
    pub name: String,
    pub line1: String,
    pub line2: String,

    pub inc: f64,
    pub raan: f64,
    pub ecc: f64,
    pub argp: f64,
    pub mean_anom: f64,
    pub mean_motion: f64,
}

pub struct TleParser {
    mu: f64,
}

impl Default for TleParser {
    fn default() -> Self {
        Self::new()
    }
}

impl TleParser {
    pub fn new() -> Self {
        Self { mu: 3.986_004_418e14 }
    }

    pub fn parse_three_lines(&self, name: &str, l1: &str, l2: &str) -> anyhow::Result<Tle> {
        let inc = l2[8..16].trim().parse::<f64>()?.to_radians();
        let raan = l2[17..25].trim().parse::<f64>()?.to_radians();
        let ecc = format!("0.{}", l2[26..33].trim()).parse::<f64>()?;
        let argp = l2[34..42].trim().parse::<f64>()?.to_radians();
        let mean_anom = l2[43..51].trim().parse::<f64>()?.to_radians();
        let mean_motion = l2[52..63].trim().parse::<f64>()?;

        Ok(Tle {
            name: name.trim().to_string(),
            line1: l1.trim().to_string(),
            line2: l2.trim().to_string(),
            inc,
            raan,
            ecc,
            argp,
            mean_anom,
            mean_motion,
        })
    }

    pub fn parse_block(&self, text: &str) -> anyhow::Result<Vec<Tle>> {
        let lines: Vec<&str> = text.lines().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        let mut out = Vec::new();

        let mut i = 0;
        while i + 2 < lines.len() {
            let name = lines[i];
            let l1 = lines[i + 1];
            let l2 = lines[i + 2];
            if l1.starts_with('1') && l2.starts_with('2') {
                out.push(self.parse_three_lines(name, l1, l2)?);
                i += 3;
            } else {
                i += 1;
            }
        }

        Ok(out)
    }

    pub async fn fetch_celestrak(&self, category: &str) -> anyhow::Result<Vec<Tle>> {
        let url = format!("https://www.celestrak.com/NORAD/elements/{}.txt", category);
        let body = reqwest::get(url).await?.text().await?;
        self.parse_block(&body)
    }

    pub fn state_from_tle(&self, tle: &Tle) -> anyhow::Result<(Vector3<f64>, Vector3<f64>)> {
        let n = tle.mean_motion * 2.0 * std::f64::consts::PI / 86400.0;
        let a = (self.mu / (n * n)).cbrt();

        let e = tle.ecc;
        let m = tle.mean_anom;
        let ecc_anom = solve_kepler(m, e);
        let nu = 2.0
            * ((1.0 + e).sqrt() * (ecc_anom / 2.0).sin())
                .atan2((1.0 - e).sqrt() * (ecc_anom / 2.0).cos());

        let p = a * (1.0 - e * e);
        let rmag = p / (1.0 + e * nu.cos());

        let r_pf = Vector3::new(rmag * nu.cos(), rmag * nu.sin(), 0.0);
        let h = (self.mu * p).sqrt();
        let v_pf = Vector3::new(-nu.sin() * h / p, (e + nu.cos()) * h / p, 0.0);

        let (ci, si) = (tle.inc.cos(), tle.inc.sin());
        let (cO, sO) = (tle.raan.cos(), tle.raan.sin());
        let (cw, sw) = (tle.argp.cos(), tle.argp.sin());

        let r11 = cO * cw - sO * sw * ci;
        let r12 = -cO * sw - sO * cw * ci;
        let r13 = sO * si;
        let r21 = sO * cw + cO * sw * ci;
        let r22 = -sO * sw + cO * cw * ci;
        let r23 = -cO * si;
        let r31 = sw * si;
        let r32 = cw * si;
        let r33 = ci;

        let rot = |v: Vector3<f64>| {
            Vector3::new(
                r11 * v.x + r12 * v.y + r13 * v.z,
                r21 * v.x + r22 * v.y + r23 * v.z,
                r31 * v.x + r32 * v.y + r33 * v.z,
            )
        };

        Ok((rot(r_pf), rot(v_pf)))
    }
}

fn solve_kepler(m: f64, e: f64) -> f64 {
    let m = m.rem_euclid(2.0 * std::f64::consts::PI);
    let mut x = if e < 0.8 { m } else { std::f64::consts::PI };

    for _ in 0..50 {
        let f = x - e * x.sin() - m;
        let fp = 1.0 - e * x.cos();
        if fp.abs() < 1e-12 {
            break;
        }
        let next = x - f / fp;
        if (next - x).abs() < 1e-12 {
            return next;
        }
        x = next;
    }

    x
}

