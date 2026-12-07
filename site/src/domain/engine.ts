import type { GeneratedMnemonic, GenerationRequest } from "./types";

/** The browser-facing port used by the generator feature. */
export interface Bip39Engine {
  generate(request: GenerationRequest): Promise<GeneratedMnemonic>;
}

/** A factory keeps WASM loading out of React components. */
export type EngineFactory = () => Promise<Bip39Engine>;
