import { useEffect, useState } from "react";
import { toError, type Bip39Engine, type EngineFactory, type WasmStatus } from "@/domain";

type EngineState =
  | { status: "loading"; engine: null; error: null }
  | { status: "ready"; engine: Bip39Engine; error: null }
  | { status: "error"; engine: null; error: Error };

export interface WasmEngineState {
  status: WasmStatus;
  engine: Bip39Engine | null;
  error: Error | null;
}

export function useWasmEngine(factory: EngineFactory): WasmEngineState {
  const [state, setState] = useState<EngineState>({
    status: "loading",
    engine: null,
    error: null,
  });

  useEffect(() => {
    let active = true;
    setState({ status: "loading", engine: null, error: null });

    Promise.resolve()
      .then(factory)
      .then((engine) => {
        if (active) setState({ status: "ready", engine, error: null });
      })
      .catch((error: unknown) => {
        if (active) setState({ status: "error", engine: null, error: toError(error) });
      });

    return () => {
      active = false;
    };
  }, [factory]);

  return state;
}
