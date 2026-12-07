import type { EntropySample } from "@/domain";

export async function collectUserEntropy(
  samples: readonly EntropySample[],
): Promise<Uint8Array> {
  if (samples.length === 0) return new Uint8Array();

  if (!globalThis.crypto?.subtle) {
    throw new Error(
      "Web Crypto is unavailable; serve this page over https:// or http://localhost.",
    );
  }

  const buffer = new ArrayBuffer(samples.length * 24);
  const view = new DataView(buffer);
  samples.forEach((sample, index) => {
    const offset = index * 24;
    view.setFloat32(offset, sample.x, true);
    view.setFloat32(offset + 4, sample.y, true);
    view.setFloat32(offset + 8, sample.deltaTime, true);
    view.setFloat32(offset + 12, sample.deltaX, true);
    view.setFloat32(offset + 16, sample.deltaY, true);
    view.setFloat32(offset + 20, sample.pressure, true);
  });

  const digest = await globalThis.crypto.subtle.digest("SHA-256", buffer);
  return new Uint8Array(digest);
}
