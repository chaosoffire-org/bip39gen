import type { EntropySample } from "@/domain";

const GRID_SIZE = 24;
const GRID_COLOR = "rgba(31, 29, 26, 0.07)";
const TRAIL_COLOR = "rgba(31, 90, 69, 0.65)";
const DOT_COLOR = "rgba(31, 90, 69, 0.8)";

export function renderEntropyPad(
  canvas: HTMLCanvasElement,
  samples: readonly EntropySample[],
): void {
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return;

  const dpr = window.devicePixelRatio || 1;
  const width = Math.max(1, Math.floor(rect.width * dpr));
  const height = Math.max(1, Math.floor(rect.height * dpr));
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;

  const context = canvas.getContext("2d");
  if (!context) return;

  context.setTransform(dpr, 0, 0, dpr, 0, 0);
  context.clearRect(0, 0, rect.width, rect.height);
  drawGrid(context, rect.width, rect.height);
  drawTrail(context, samples);
}

function drawGrid(
  context: CanvasRenderingContext2D,
  width: number,
  height: number,
): void {
  context.strokeStyle = GRID_COLOR;
  context.lineWidth = 1;
  for (let x = 0; x <= width; x += GRID_SIZE) {
    context.beginPath();
    context.moveTo(x, 0);
    context.lineTo(x, height);
    context.stroke();
  }
  for (let y = 0; y <= height; y += GRID_SIZE) {
    context.beginPath();
    context.moveTo(0, y);
    context.lineTo(width, y);
    context.stroke();
  }
}

function drawTrail(
  context: CanvasRenderingContext2D,
  samples: readonly EntropySample[],
): void {
  if (samples.length < 2) return;

  context.lineWidth = 1.5;
  context.strokeStyle = TRAIL_COLOR;
  context.beginPath();
  context.moveTo(samples[0].x, samples[0].y);
  for (let index = 1; index < samples.length; index++) {
    context.lineTo(samples[index].x, samples[index].y);
  }
  context.stroke();

  const last = samples[samples.length - 1];
  context.fillStyle = DOT_COLOR;
  context.beginPath();
  context.arc(last.x, last.y, 2.3, 0, Math.PI * 2);
  context.fill();
}
