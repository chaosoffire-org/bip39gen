import {
  toWordCount,
  type AddressMap,
  type Bip39Engine,
  type DerivationTrace,
  type GeneratedMnemonic,
  type GenerationRequest,
} from "@/domain";
import { loadBip39Wasm } from "./loader";
import type { RawAddresses, RawMnemonic, RawTrace, RawWasmModule } from "./raw";

export class WasmBip39Engine implements Bip39Engine {
  constructor(private readonly wasm: RawWasmModule) {}

  async generate(request: GenerationRequest): Promise<GeneratedMnemonic> {
    const raw = this.generateRaw(request);
    const words = toWordCount(raw.words);

    if (
      (request.kind === "hex" || request.kind === "base64") &&
      words !== request.expectedWords
    ) {
      throw new Error(
        `Input is ${words} words; select ${words} or change the input.`,
      );
    }

    let addresses: AddressMap | null = null;
    try {
      addresses = toAddressMap(this.wasm.derive_addresses(raw.phrase));
    } catch (error) {
      console.error("Address derivation failed", error);
    }

    return {
      phrase: raw.phrase,
      words,
      trace: toTrace(raw.trace),
      addresses,
    };
  }

  private generateRaw(request: GenerationRequest): RawMnemonic {
    switch (request.kind) {
      case "random":
        return this.wasm.generate_random(request.words);
      case "rng":
        return this.wasm.generate_from_rng(
          request.userEntropy,
          request.sources,
          request.words,
        );
      case "hex":
        return this.wasm.generate_from_hex(request.input);
      case "base64":
        return this.wasm.generate_from_base64(request.input);
      case "passphrase":
        return this.wasm.generate_from_passphrase(
          request.passphrase,
          request.words,
        );
      case "hybrid":
        return this.wasm.generate_hybrid(request.sources, request.words);
    }
  }
}

export async function createWasmEngine(): Promise<Bip39Engine> {
  return new WasmBip39Engine(await loadBip39Wasm());
}

function toTrace(trace: RawTrace | undefined): DerivationTrace | undefined {
  if (!trace?.input_hex) return undefined;
  return {
    inputHex: trace.input_hex,
    saltHex: trace.salt_hex,
  };
}

function toAddressMap(raw: RawAddresses): AddressMap {
  if (
    typeof raw.bitcoin !== "string" ||
    typeof raw.ethereum !== "string" ||
    typeof raw.solana !== "string" ||
    typeof raw.tron !== "string"
  ) {
    throw new Error("Address derivation returned an incomplete result.");
  }
  return {
    bitcoin: raw.bitcoin,
    ethereum: raw.ethereum,
    solana: raw.solana,
    tron: raw.tron,
  };
}
