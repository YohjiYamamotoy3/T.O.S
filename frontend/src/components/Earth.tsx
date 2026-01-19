import React, { useMemo, useRef } from "react";
import { useFrame } from "@react-three/fiber";
import type { Mesh } from "three";

const EARTH_RADIUS_M = 6_378_137;

export default function Earth({ scale }: { scale: number }) {
  const ref = useRef<Mesh>(null);

  useFrame(() => {
    if (ref.current) ref.current.rotation.y += 0.00012;
  });

  const radius = useMemo(() => EARTH_RADIUS_M * scale, [scale]);

  return (
    <mesh ref={ref}>
      <sphereGeometry args={[radius, 64, 64]} />
      <meshStandardMaterial
        color="#1b4c8a"
        roughness={0.85}
        metalness={0.15}
        emissive="#071326"
        emissiveIntensity={0.15}
      />
    </mesh>
  );
}

