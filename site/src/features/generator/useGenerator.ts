import { useCallback, useRef, useState } from "react";
import {
  toError,
  type Bip39Engine,
  type GeneratedMnemonic,
  type GenerationRequest,
} from "@/domain";

type RequestInput = GenerationRequest | Promise<GenerationRequest>;

export interface GeneratorState {
  busy: boolean;
  result: GeneratedMnemonic | null;
  error: Error | null;
  run: (input: RequestInput) => Promise<void>;
}

export function useGenerator(engine: Bip39Engine | null): GeneratorState {
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<GeneratedMnemonic | null>(null);
  const [error, setError] = useState<Error | null>(null);
  const runId = useRef(0);

  const run = useCallback(
    async (input: RequestInput) => {
      if (!engine) return;

      const id = ++runId.current;
      setBusy(true);
      setError(null);

      try {
        await paintBusyState();
        const request = await input;
        const generated = await engine.generate(request);
        if (id === runId.current) setResult(generated);
      } catch (cause) {
        if (id === runId.current) {
          setResult(null);
          setError(toError(cause));
        }
      } finally {
        if (id === runId.current) setBusy(false);
      }
    },
    [engine],
  );

  return { busy, result, error, run };
}

function paintBusyState(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 30));
}
