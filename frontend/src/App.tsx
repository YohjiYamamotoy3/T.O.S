import React, { useEffect, useMemo, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { OrbitControls, PerspectiveCamera, Stars } from "@react-three/drei";

import { fetchTle, listSats, startSim, stopSim, type Sat } from "./api/client";
import ControlPanel from "./components/ControlPanel";
import Earth from "./components/Earth";
import Satellite from "./components/Satellite";
import { useWs } from "./hooks/useWs";
import "./App.css";

const SCALE = 1e-6; // meters -> scene units

export default function App() {
  const [sats, setSats] = useState<Sat[]>([]);
  const [running, setRunning] = useState(false);

  const { connected, last } = useWs("ws://127.0.0.1:8080/ws");

  useEffect(() => {
    listSats().then(setSats).catch(() => {});
  }, []);

  useEffect(() => {
    if (last?.type === "update") {
      // backend ws uses { position, velocity }, REST uses { position_m, velocity_m_s }
      // keep rendering from REST shape; patch what we need.
      setSats((prev) => {
        const map = new Map(prev.map((s) => [s.id, s]));
        for (const u of last.satellites) {
          const old = map.get(u.id);
          if (!old) continue;
          map.set(u.id, {
            ...old,
            color: u.color,
            position_m: [u.position[0], u.position[1], u.position[2]],
            velocity_m_s: [u.velocity[0], u.velocity[1], u.velocity[2]]
          });
        }
        return Array.from(map.values());
      });
    }
  }, [last]);

  const sceneSats = useMemo(
    () =>
      sats.map((s) => ({
        id: s.id,
        color: s.color,
        p: [s.position_m[0] * SCALE, s.position_m[1] * SCALE, s.position_m[2] * SCALE] as [
          number,
          number,
          number
        ]
      })),
    [sats]
  );

  return (
    <div className="app">
      <Canvas gl={{ antialias: true, alpha: false }}>
        <PerspectiveCamera makeDefault position={[0, 0, 15]} fov={50} />
        <ambientLight intensity={0.55} />
        <directionalLight position={[10, 10, 6]} intensity={1.05} />
        <pointLight position={[-10, -10, -10]} intensity={0.45} />

        <Stars radius={100} depth={50} count={5000} factor={4} />

        <Earth scale={SCALE} />
        {sceneSats.map((s) => (
          <Satellite key={s.id} position={s.p} color={s.color} />
        ))}

        <OrbitControls enablePan enableZoom enableRotate minDistance={5} maxDistance={120} />
      </Canvas>

      <ControlPanel
        connected={connected}
        sats={sats}
        running={running}
        onFetch={async (category, limit) => {
          await fetchTle(category, limit);
          const next = await listSats();
          setSats(next);
        }}
        onStart={async (duration_s, dt_s, time_scale) => {
          await startSim(duration_s, dt_s, time_scale);
          setRunning(true);
        }}
        onStop={async () => {
          await stopSim();
          setRunning(false);
        }}
      />
    </div>
  );
}

