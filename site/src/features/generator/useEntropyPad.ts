import { useCallback, useEffect, useRef, useState } from "react";
import type { PointerEvent as ReactPointerEvent, RefObject } from "react";
import { MAX_ENTROPY_SAMPLES, type EntropySample } from "@/domain";
import { renderEntropyPad } from "@/infrastructure/canvas";

interface EntropyPadOptions {
  active: boolean;
  maxSamples?: number;
}

export interface EntropyPadController {
  canvasRef: RefObject<HTMLCanvasElement | null>;
  samples: EntropySample[];
  handlePointerMove: (event: ReactPointerEvent<HTMLCanvasElement>) => void;
  reset: () => void;
}

export function useEntropyPad({
  active,
  maxSamples = MAX_ENTROPY_SAMPLES,
}: EntropyPadOptions): EntropyPadController {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [samples, setSamples] = useState<EntropySample[]>([]);
  const samplesRef = useRef(samples);
  const nextSampleAt = useRef(0);
  const lastSampleAt = useRef(0);

  useEffect(() => {
    samplesRef.current = samples;
  }, [samples]);

  useEffect(() => {
    if (!active) return;
    const frame = requestAnimationFrame(() => {
      const canvas = canvasRef.current;
      if (canvas) renderEntropyPad(canvas, samples);
    });
    return () => cancelAnimationFrame(frame);
  }, [active, samples]);

  useEffect(() => {
    if (!active) return;
    const onResize = () => {
      const canvas = canvasRef.current;
      if (canvas) renderEntropyPad(canvas, samplesRef.current);
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [active]);

  const handlePointerMove = useCallback(
    (event: ReactPointerEvent<HTMLCanvasElement>) => {
      if (!active) return;
      event.preventDefault();

      const now = performance.now();
      if (now < nextSampleAt.current) return;
      nextSampleAt.current = now + 40 + Math.random() * 60;

      const canvas = canvasRef.current;
      if (!canvas) return;
      const rect = canvas.getBoundingClientRect();

      const sample: EntropySample = {
        x: event.clientX - rect.left,
        y: event.clientY - rect.top,
        deltaTime: lastSampleAt.current ? now - lastSampleAt.current : 0,
        deltaX: event.movementX || 0,
        deltaY: event.movementY || 0,
        pressure: event.pressure || 0,
      };
      lastSampleAt.current = now;

      setSamples((current) => [...current.slice(-(maxSamples - 1)), sample]);
    },
    [active, maxSamples],
  );

  const reset = useCallback(() => {
    setSamples([]);
    lastSampleAt.current = 0;
    nextSampleAt.current = 0;
  }, []);

  return { canvasRef, samples, handlePointerMove, reset };
}
