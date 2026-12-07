import { describe, expect, test } from "bun:test";
import { generatorFormReducer, initialGeneratorForm } from "./form";
import type { GeneratorFormAction } from "./form";

function apply(...actions: GeneratorFormAction[]) {
  return actions.reduce(generatorFormReducer, initialGeneratorForm);
}

describe("generatorFormReducer", () => {
  test("switches word count, advanced, and mode", () => {
    expect(apply({ type: "words/set", words: 24 }).words).toBe(24);
    expect(apply({ type: "advanced/set", enabled: true }).advanced).toBe(true);
    expect(apply({ type: "mode/set", mode: "deterministic" }).mode).toBe(
      "deterministic",
    );
  });

  test("updates RNG toggles and values", () => {
    const state = apply(
      { type: "rng/toggle", field: "hex", enabled: true },
      { type: "rng/value", field: "hex", value: "6162" },
      { type: "rng/toggle", field: "mouse", enabled: false },
    );
    expect(state.rng.useHex).toBe(true);
    expect(state.rng.hex).toBe("6162");
    expect(state.rng.mouse).toBe(false);
  });

  test("updates deterministic source, values, and hybrid fields", () => {
    const state = apply(
      { type: "deterministic/source", source: "hybrid" },
      { type: "deterministic/value", field: "hex", value: "aa" },
      { type: "hybrid/value", field: "base64", value: "YQ==" },
    );
    expect(state.deterministic.source).toBe("hybrid");
    expect(state.deterministic.hex).toBe("aa");
    expect(state.deterministic.hybrid.base64).toBe("YQ==");
  });

  test("does not mutate the previous state", () => {
    const next = apply({ type: "words/set", words: 24 });
    expect(initialGeneratorForm.words).toBe(12);
    expect(next).not.toBe(initialGeneratorForm);
  });
});
