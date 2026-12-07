import {
  assertNever,
  splitLines,
  splitList,
  type EntropySample,
  type GenerationRequest,
  type GeneratorForm,
} from "@/domain";
import { collectUserEntropy } from "@/infrastructure/entropy";

export async function buildGenerationRequest(
  form: GeneratorForm,
  samples: readonly EntropySample[],
): Promise<GenerationRequest> {
  if (!form.advanced) {
    return { kind: "random", words: form.words };
  }

  if (form.mode === "rng") {
    return {
      kind: "rng",
      words: form.words,
      userEntropy: form.rng.mouse
        ? await collectUserEntropy(samples)
        : new Uint8Array(),
      sources: {
        hex: form.rng.useHex ? splitList(form.rng.hex) : [],
        base64: form.rng.useBase64 ? splitList(form.rng.base64) : [],
        passphrase:
          form.rng.usePassphrase && form.rng.passphrase
            ? [form.rng.passphrase]
            : [],
      },
    };
  }

  const deterministic = form.deterministic;
  switch (deterministic.source) {
    case "base64":
      return {
        kind: "base64",
        input: deterministic.base64,
        expectedWords: form.words,
      };
    case "hex":
      return {
        kind: "hex",
        input: deterministic.hex,
        expectedWords: form.words,
      };
    case "passphrase":
      if (!deterministic.passphrase) {
        throw new Error("Passphrase must not be empty.");
      }
      return {
        kind: "passphrase",
        passphrase: deterministic.passphrase,
        words: form.words,
      };
    case "hybrid":
      return {
        kind: "hybrid",
        words: form.words,
        sources: {
          random: false,
          hex: splitList(deterministic.hybrid.hex),
          base64: splitList(deterministic.hybrid.base64),
          passphrase: splitLines(deterministic.hybrid.passphrase),
        },
      };
    default:
      return assertNever(deterministic.source);
  }
}
