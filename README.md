# Orbital Simulator (Rust + React + Three.js)

Fast orbital playground with a clean 3D viewer.

- **Backend (Rust)**: state propagation + TLE fetch/parse
- **Frontend (React/TS + Three.js)**: Earth + satellites, live updates over WebSocket
- **APIs**: REST for setup, WS for streaming positions

This is intentionally a practical demo: it’s stable, readable, and easy to extend.

## Features

- Fetch real TLE sets from CelesTrak
- Spawn satellites from TLE
- Start/stop a simple propagation loop
- WebSocket stream of live states
- Smooth 3D viewer with controls

## Quickstart

See `QUICKSTART.md`.

## API

Backend runs on `http://127.0.0.1:8080`.

- **GET** `/api/health`
- **GET** `/api/satellites`
- **POST** `/api/satellites`
  - body: `{ "tle_block": "...\n1 ...\n2 ...", "color": "white" }`
- **POST** `/api/tle/fetch`
  - body: `{ "category": "weather", "limit": 5 }`
- **POST** `/api/sim/start`
  - body: `{ "duration_s": 3600, "dt_s": 10, "time_scale": 60 }`
- **POST** `/api/sim/stop`
- **WS** `ws://127.0.0.1:8080/ws`

## Notes

- `frontend/node_modules`, `frontend/build`, and `backend/target` are ignored.
- If your `npm install` complains about TypeScript peer deps, this repo pins `typescript@4.9.x` on purpose (CRA 5).


