use crate::orbital::{OrbitalModel, OrbitalState};
use crate::tle::Tle;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Sat {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub tle: Option<Tle>,
    pub model: OrbitalModel,
    pub state: OrbitalState,
}

#[derive(Clone)]
pub struct AppState {
    pub satellites: Arc<RwLock<Vec<Sat>>>,
    pub sim_running: Arc<RwLock<bool>>,
}

#[derive(Debug, Deserialize)]
pub struct FetchTleRequest {
    pub category: String,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct AddSatelliteRequest {
    pub tle_block: String,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StartSimRequest {
    pub duration_s: f64,
    pub dt_s: Option<f64>,
    pub time_scale: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct SatResponse {
    pub id: String,
    pub name: String,
    pub color: String,
    pub position_m: [f64; 3],
    pub velocity_m_s: [f64; 3],
    pub altitude_m: f64,
}

