use axum::{
    extract::Extension,
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

use crate::api::state::{AddSatelliteRequest, AppState, FetchTleRequest, Sat, SatResponse, StartSimRequest};
use crate::config::{DEFAULT_DT, DEFAULT_TIME_SCALE};
use crate::integrator::rk4;
use crate::orbital::{OrbitalModel, OrbitalState};
use crate::tle::TleParser;

pub async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

pub async fn get_satellites(
    Extension(state): Extension<Arc<AppState>>,
) -> Result<Json<Vec<SatResponse>>, StatusCode> {
    let sats = state.satellites.read().await;
    Ok(Json(
        sats.iter()
            .map(|s| {
                let el = s.model.elements(s.state.r, s.state.v);
                SatResponse {
                    id: s.id.to_string(),
                    name: s.name.clone(),
                    color: s.color.clone(),
                    position_m: [s.state.r.x, s.state.r.y, s.state.r.z],
                    velocity_m_s: [s.state.v.x, s.state.v.y, s.state.v.z],
                    altitude_m: el.altitude,
                }
            })
            .collect(),
    ))
}

pub async fn add_satellite(
    Extension(state): Extension<Arc<AppState>>,
    Json(req): Json<AddSatelliteRequest>,
) -> Result<Json<Value>, StatusCode> {
    let parser = TleParser::new();
    let tle = parser.parse_block(&req.tle_block).map_err(|_| StatusCode::BAD_REQUEST)?
        .into_iter()
        .next()
        .ok_or(StatusCode::BAD_REQUEST)?;

    let (r, v) = parser.state_from_tle(&tle).map_err(|_| StatusCode::BAD_REQUEST)?;
    let sat = Sat {
        id: Uuid::new_v4(),
        name: tle.name.clone(),
        color: req.color.unwrap_or_else(|| "white".to_string()),
        tle: Some(tle),
        model: OrbitalModel::default(),
        state: OrbitalState { r, v, t: 0.0 },
    };

    let id = sat.id.to_string();
    state.satellites.write().await.push(sat);
    Ok(Json(json!({ "id": id })))
}

pub async fn fetch_tle(
    Extension(state): Extension<Arc<AppState>>,
    Json(req): Json<FetchTleRequest>,
) -> Result<Json<Value>, StatusCode> {
    let parser = TleParser::new();
    let list = parser.fetch_celestrak(&req.category).await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    let limit = req.limit.unwrap_or(10).min(100);

    let palette = ["red", "green", "blue", "yellow", "cyan", "magenta", "orange", "white"];

    let mut added = Vec::new();
    let mut sats = state.satellites.write().await;
    for (i, tle) in list.into_iter().take(limit).enumerate() {
        let (r, v) = match parser.state_from_tle(&tle) {
            Ok(x) => x,
            Err(_) => continue,
        };

        let sat = Sat {
            id: Uuid::new_v4(),
            name: tle.name.clone(),
            color: palette[i % palette.len()].to_string(),
            tle: Some(tle),
            model: OrbitalModel::default(),
            state: OrbitalState { r, v, t: 0.0 },
        };

        added.push(json!({ "id": sat.id.to_string(), "name": sat.name }));
        sats.push(sat);
    }

    Ok(Json(json!({ "count": added.len(), "added": added })))
}

pub async fn start_sim(
    Extension(state): Extension<Arc<AppState>>,
    Json(req): Json<StartSimRequest>,
) -> Result<Json<Value>, StatusCode> {
    {
        let mut running = state.sim_running.write().await;
        if *running {
            return Err(StatusCode::CONFLICT);
        }
        *running = true;
    }

    let dt = req.dt_s.unwrap_or(DEFAULT_DT).max(0.1);
    let scale = req.time_scale.unwrap_or(DEFAULT_TIME_SCALE).max(0.1);
    let duration = req.duration_s.max(0.0);

    let state2 = state.clone();
    tokio::spawn(async move {
        let t_end = duration;
        let mut t = 0.0;

        while t < t_end {
            if !*state2.sim_running.read().await {
                break;
            }

            // update in place
            let mut sats = state2.satellites.write().await;
            for sat in sats.iter_mut() {
                let s0 = sat.state;
                let model = sat.model.clone();
                let step_dt = dt * scale;

                let s1 = rk4::step(s0.t, s0, step_dt, |tt, ss| model.accel(tt, ss));
                sat.state = s1;
            }

            t += dt * scale;
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        }

        *state2.sim_running.write().await = false;
    });

    Ok(Json(json!({ "status": "started" })))
}

pub async fn stop_sim(Extension(state): Extension<Arc<AppState>>) -> Result<Json<Value>, StatusCode> {
    *state.sim_running.write().await = false;
    Ok(Json(json!({ "status": "stopped" })))
}

