import { isRawWasmModule, type RawWasmModule } from "./raw";

function wasmModuleUrl(): string {
  const base = import.meta.env.BASE_URL.endsWith("/")
    ? import.meta.env.BASE_URL
    : `${import.meta.env.BASE_URL}/`;
  return `${base}wasm/bip39gen_wasm.js`;
}

export async function loadBip39Wasm(): Promise<RawWasmModule> {
  const imported: unknown = await import(/* @vite-ignore */ wasmModuleUrl());
  if (!isRawWasmModule(imported)) {
    throw new Error("The BIP39 WebAssembly module could not be loaded.");
  }
  await imported.default();
  return imported;
}
