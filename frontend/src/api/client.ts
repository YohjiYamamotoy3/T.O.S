import axios from "axios";

const http = axios.create({
  baseURL: "http://127.0.0.1:8080/api",
  headers: { "Content-Type": "application/json" },
});

export type Sat = {
  id: string;
  name: string;
  color: string;
  position_m: [number, number, number];
  velocity_m_s: [number, number, number];
  altitude_m: number;
};

export async function listSats(): Promise<Sat[]> {
  const res = await http.get<Sat[]>("/satellites");
  return res.data;
}

export async function fetchTle(category: string, limit: number): Promise<void> {
  await http.post("/tle/fetch", { category, limit });
}

export async function startSim(duration_s: number, dt_s: number, time_scale: number): Promise<void> {
  await http.post("/sim/start", { duration_s, dt_s, time_scale });
}

export async function stopSim(): Promise<void> {
  await http.post("/sim/stop");
}

