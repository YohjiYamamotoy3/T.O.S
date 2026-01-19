import React, { useMemo, useState } from "react";
import type { Sat } from "../api/client";
import "./ControlPanel.css";

type Props = {
  connected: boolean;
  sats: Sat[];
  running: boolean;
  onFetch: (category: string, limit: number) => void;
  onStart: (duration_s: number, dt_s: number, time_scale: number) => void;
  onStop: () => void;
};

const categories: Array<{ id: string; label: string }> = [
  { id: "stations", label: "Stations" },
  { id: "weather", label: "Weather" },
  { id: "noaa", label: "NOAA" },
  { id: "goes", label: "GOES" },
  { id: "gps-ops", label: "GPS" },
  { id: "iridium", label: "Iridium" }
];

export default function ControlPanel(props: Props) {
  const [cat, setCat] = useState("weather");
  const [limit, setLimit] = useState(5);
  const [duration, setDuration] = useState(3600);
  const [dt, setDt] = useState(10);
  const [scale, setScale] = useState(60);

  const status = useMemo(() => (props.connected ? "Connected" : "Disconnected"), [props.connected]);

  return (
    <div className="panel">
      <h1>Orbital Simulator</h1>
      <div className="row">
        <span className={`dot ${props.connected ? "ok" : ""}`} />
        <span>{status}</span>
      </div>

      <div className="section">
        <h2>Load satellites</h2>
        <select className="select" value={cat} onChange={(e) => setCat(e.target.value)}>
          {categories.map((c) => (
            <option key={c.id} value={c.id}>
              {c.label}
            </option>
          ))}
        </select>
        <input
          className="input"
          type="number"
          min={1}
          max={100}
          value={limit}
          onChange={(e) => setLimit(Number(e.target.value) || 1)}
        />
        <button className="btn" onClick={() => props.onFetch(cat, limit)}>
          Fetch TLE
        </button>
      </div>

      <div className="section">
        <h2>Simulation</h2>
        <input
          className="input"
          type="number"
          value={duration}
          onChange={(e) => setDuration(Number(e.target.value) || 0)}
          placeholder="Duration (s)"
        />
        <div className="grid2">
          <input
            className="input"
            type="number"
            value={dt}
            onChange={(e) => setDt(Number(e.target.value) || 1)}
            placeholder="dt (s)"
          />
          <input
            className="input"
            type="number"
            value={scale}
            onChange={(e) => setScale(Number(e.target.value) || 1)}
            placeholder="Time scale"
          />
        </div>
        <div className="grid2">
          <button
            className="btn primary"
            disabled={props.running || props.sats.length === 0}
            onClick={() => props.onStart(duration, dt, scale)}
          >
            {props.running ? "Running..." : "Start"}
          </button>
          <button className="btn danger" disabled={!props.running} onClick={props.onStop}>
            Stop
          </button>
        </div>
      </div>

      <div className="section">
        <h2>Satellites ({props.sats.length})</h2>
        <div className="list">
          {props.sats.map((s) => (
            <div key={s.id} className="item">
              <span className="swatch" style={{ background: s.color }} />
              <span className="name">{s.name}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

