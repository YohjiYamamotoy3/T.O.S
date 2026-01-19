import { useEffect, useRef, useState } from "react";

type WsUpdate = {
  type: "update";
  satellites: Array<{
    id: string;
    name: string;
    color: string;
    position: [number, number, number];
    velocity: [number, number, number];
  }>;
  ts: number;
};

export function useWs(url: string) {
  const [connected, setConnected] = useState(false);
  const [last, setLast] = useState<WsUpdate | null>(null);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    let alive = true;
    let timer: number | undefined;

    const connect = () => {
      if (!alive) return;
      const ws = new WebSocket(url);
      wsRef.current = ws;

      ws.onopen = () => alive && setConnected(true);
      ws.onclose = () => {
        if (!alive) return;
        setConnected(false);
        timer = window.setTimeout(connect, 1500);
      };
      ws.onerror = () => {
        // we'll reconnect on close anyway
      };
      ws.onmessage = (evt) => {
        if (!alive) return;
        try {
          setLast(JSON.parse(evt.data));
        } catch {
          // ignore bad frames
        }
      };
    };

    connect();
    return () => {
      alive = false;
      if (timer) window.clearTimeout(timer);
      wsRef.current?.close();
    };
  }, [url]);

  return { connected, last };
}

