import type { EntropySample } from "@/domain";

const GRID_SIZE = 24;
const GRID_COLOR = "rgba(31, 29, 26, 0.07)";
const SAMPLE_COLOR = "rgba(94, 234, 212, 0.78)";
const LATEST_SAMPLE_COLOR = "rgba(134, 239, 172, 0.95)";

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
  drawSamples(context, samples);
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

function drawSamples(
  context: CanvasRenderingContext2D,
  samples: readonly EntropySample[],
): void {
  for (const sample of samples) {
    context.fillStyle = SAMPLE_COLOR;
    context.beginPath();
    context.arc(sample.x, sample.y, 1.7, 0, Math.PI * 2);
    context.fill();
  }

  const latest = samples[samples.length - 1];
  if (!latest) return;
  context.fillStyle = LATEST_SAMPLE_COLOR;
  context.beginPath();
  context.arc(latest.x, latest.y, 2.4, 0, Math.PI * 2);
  context.fill();
}
