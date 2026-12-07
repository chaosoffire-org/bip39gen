export const WORD_COUNTS = [12, 24] as const;

export type WordCount = (typeof WORD_COUNTS)[number];

export type GeneratorMode = "rng" | "deterministic";

export type DeterministicSource = "base64" | "hex" | "passphrase" | "hybrid";

export type WasmStatus = "loading" | "ready" | "error";

export interface EntropySources {
  hex: string[];
  base64: string[];
  passphrase: string[];
}

export interface HybridSources {
  random: boolean;
  hex: string[];
  base64: string[];
  passphrase: string[];
}

export type AddressChain = "bitcoin" | "ethereum" | "solana" | "tron";

export type AddressMap = Record<AddressChain, string>;

export interface DerivationTrace {
  inputHex: string;
  saltHex?: string;
}

export interface GeneratedMnemonic {
  phrase: string;
  words: WordCount;
  trace?: DerivationTrace;
  addresses: AddressMap | null;
}

export type GenerationRequest =
  | { kind: "random"; words: WordCount }
  | {
      kind: "rng";
      words: WordCount;
      userEntropy: Uint8Array;
      sources: EntropySources;
    }
  | { kind: "hex"; input: string; expectedWords: WordCount }
  | { kind: "base64"; input: string; expectedWords: WordCount }
  | { kind: "passphrase"; passphrase: string; words: WordCount }
  | { kind: "hybrid"; words: WordCount; sources: HybridSources };
