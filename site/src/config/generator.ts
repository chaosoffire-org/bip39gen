import type { AddressChain, DeterministicSource } from "@/domain";

export const ADDRESS_CHAINS: readonly AddressChain[] = [
  "bitcoin",
  "ethereum",
  "solana",
  "tron",
];

export const ADDRESS_LABELS: Record<AddressChain, string> = {
  bitcoin: "Bitcoin",
  ethereum: "Ethereum (EVM)",
  solana: "Solana",
  tron: "TRON",
};

export const DETERMINISTIC_SOURCES: ReadonlyArray<{
  value: DeterministicSource;
  label: string;
  testId: string;
}> = [
  { value: "base64", label: "Base64", testId: "det-base64" },
  { value: "hex", label: "HEX", testId: "det-hex" },
  { value: "passphrase", label: "Passphrase", testId: "det-passphrase" },
  { value: "hybrid", label: "Hybrid", testId: "det-hybrid" },
];
