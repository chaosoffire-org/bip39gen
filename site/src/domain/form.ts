import { assertNever } from "./assert";
import type { DeterministicSource, GeneratorMode, WordCount } from "./types";

export type RngToggle = "mouse" | "hex" | "base64" | "passphrase";
export type RngValueField = "hex" | "base64" | "passphrase";
export type DeterministicValueField = "base64" | "hex" | "passphrase";
export type HybridValueField = DeterministicValueField;

export interface RngForm {
  mouse: boolean;
  useHex: boolean;
  hex: string;
  useBase64: boolean;
  base64: string;
  usePassphrase: boolean;
  passphrase: string;
}

export interface HybridForm {
  base64: string;
  hex: string;
  passphrase: string;
}

export interface DeterministicForm {
  source: DeterministicSource;
  base64: string;
  hex: string;
  passphrase: string;
  hybrid: HybridForm;
}

export interface GeneratorForm {
  words: WordCount;
  advanced: boolean;
  mode: GeneratorMode;
  rng: RngForm;
  deterministic: DeterministicForm;
}

export const initialGeneratorForm: GeneratorForm = {
  words: 12,
  advanced: false,
  mode: "rng",
  rng: {
    mouse: true,
    useHex: false,
    hex: "",
    useBase64: false,
    base64: "",
    usePassphrase: false,
    passphrase: "",
  },
  deterministic: {
    source: "base64",
    base64: "",
    hex: "",
    passphrase: "",
    hybrid: {
      base64: "",
      hex: "",
      passphrase: "",
    },
  },
};

export type GeneratorFormAction =
  | { type: "words/set"; words: WordCount }
  | { type: "advanced/set"; enabled: boolean }
  | { type: "mode/set"; mode: GeneratorMode }
  | { type: "rng/toggle"; field: RngToggle; enabled: boolean }
  | { type: "rng/value"; field: RngValueField; value: string }
  | { type: "deterministic/source"; source: DeterministicSource }
  | {
      type: "deterministic/value";
      field: DeterministicValueField;
      value: string;
    }
  | { type: "hybrid/value"; field: HybridValueField; value: string };

export function generatorFormReducer(
  state: GeneratorForm,
  action: GeneratorFormAction,
): GeneratorForm {
  switch (action.type) {
    case "words/set":
      return { ...state, words: action.words };
    case "advanced/set":
      return { ...state, advanced: action.enabled };
    case "mode/set":
      return { ...state, mode: action.mode };
    case "rng/toggle":
      return { ...state, rng: toggleRng(state.rng, action.field, action.enabled) };
    case "rng/value":
      return { ...state, rng: { ...state.rng, [action.field]: action.value } };
    case "deterministic/source":
      return {
        ...state,
        deterministic: { ...state.deterministic, source: action.source },
      };
    case "deterministic/value":
      return {
        ...state,
        deterministic: {
          ...state.deterministic,
          [action.field]: action.value,
        },
      };
    case "hybrid/value":
      return {
        ...state,
        deterministic: {
          ...state.deterministic,
          hybrid: {
            ...state.deterministic.hybrid,
            [action.field]: action.value,
          },
        },
      };
    default:
      return assertNever(action);
  }
}

function toggleRng(rng: RngForm, field: RngToggle, enabled: boolean): RngForm {
  switch (field) {
    case "mouse":
      return { ...rng, mouse: enabled };
    case "hex":
      return { ...rng, useHex: enabled };
    case "base64":
      return { ...rng, useBase64: enabled };
    case "passphrase":
      return { ...rng, usePassphrase: enabled };
    default:
      return assertNever(field);
  }
}
