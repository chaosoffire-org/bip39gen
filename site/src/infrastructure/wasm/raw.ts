import type { EntropySources, HybridSources } from "@/domain";

export interface RawTrace {
  input_hex?: string;
  salt_hex?: string;
}

export interface RawMnemonic {
  phrase: string;
  words: number;
  trace?: RawTrace;
}

export interface RawAddresses {
  bitcoin?: string;
  ethereum?: string;
  solana?: string;
  tron?: string;
}

export interface RawWasmModule {
  default: () => Promise<unknown>;
  generate_random(words: number): RawMnemonic;
  generate_from_rng(
    userEntropy: Uint8Array,
    sources: EntropySources,
    words: number,
  ): RawMnemonic;
  generate_from_hex(input: string): RawMnemonic;
  generate_from_base64(input: string): RawMnemonic;
  generate_from_passphrase(passphrase: string, words: number): RawMnemonic;
  generate_hybrid(sources: HybridSources, words: number): RawMnemonic;
  derive_addresses(phrase: string): RawAddresses;
}

const REQUIRED_FUNCTIONS = [
  "generate_random",
  "generate_from_rng",
  "generate_from_hex",
  "generate_from_base64",
  "generate_from_passphrase",
  "generate_hybrid",
  "derive_addresses",
] as const;

export function isRawWasmModule(value: unknown): value is RawWasmModule {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.default === "function" &&
    REQUIRED_FUNCTIONS.every((name) => typeof candidate[name] === "function")
  );
}
