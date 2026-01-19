import React, { useMemo, useRef } from "react";
import { useFrame } from "@react-three/fiber";
import type { Mesh } from "three";

type Props = {
  position: [number, number, number];
  color: string;
};

export default function Satellite({ position, color }: Props) {
  const ref = useRef<Mesh>(null);
  const size = 0.05;

  useFrame(() => {
    if (!ref.current) return;
    ref.current.rotation.x += 0.01;
    ref.current.rotation.y += 0.008;
  });

  const c = useMemo(() => color || "#fff", [color]);

  return (
    <mesh ref={ref} position={position}>
      <sphereGeometry args={[size, 16, 16]} />
      <meshStandardMaterial color={c} emissive={c} emissiveIntensity={0.55} />
      <pointLight color={c} intensity={0.5} distance={2} />
    </mesh>
  );
}

