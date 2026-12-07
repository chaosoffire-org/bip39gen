export interface EntropySample {
  x: number;
  y: number;
  deltaTime: number;
  deltaX: number;
  deltaY: number;
  pressure: number;
}

export const MAX_ENTROPY_SAMPLES = 256;
