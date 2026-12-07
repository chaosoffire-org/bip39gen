import { useReducer } from "react";
import {
  initialGeneratorForm,
  generatorFormReducer,
  type EngineFactory,
} from "@/domain";
import {
  buildGenerationRequest,
  useCopyFeedback,
  useEntropyPad,
  useGenerator,
  useWasmEngine,
} from "@/features/generator";
import { createWasmEngine } from "@/infrastructure/wasm/engine";
import { AdvancedPanel } from "./AdvancedPanel";
import { AdvancedToggle } from "./AdvancedToggle";
import { AddressList } from "./AddressList";
import { ErrorMessage } from "./ErrorMessage";
import { Footer } from "./Footer";
import { GenerateButton } from "./GenerateButton";
import { Header } from "./Header";
import { MnemonicOutput } from "./MnemonicOutput";
import { WordCountControl } from "./WordCountControl";

export interface GeneratorAppProps {
  engineFactory?: EngineFactory;
}

export default function GeneratorApp({
  engineFactory = createWasmEngine,
}: GeneratorAppProps) {
  const [form, dispatch] = useReducer(
    generatorFormReducer,
    initialGeneratorForm,
  );
  const engine = useWasmEngine(engineFactory);
  const generator = useGenerator(engine.engine);
  const copy = useCopyFeedback(generator.result?.phrase ?? "");
  const entropy = useEntropyPad({
    active: form.advanced && form.mode === "rng" && form.rng.mouse,
  });

  const error = generator.error ?? engine.error;
  const busy = generator.busy;
  const generateDisabled = engine.status !== "ready" || busy;

  const generate = () => {
    void generator.run(buildGenerationRequest(form, entropy.samples));
  };

  return (
    <div className="page-wrap">
      <Header status={engine.status} />

      <main className="generator-card">
        <div className="basic-row">
          <WordCountControl
            value={form.words}
            onChange={(words) => dispatch({ type: "words/set", words })}
          />
          <AdvancedToggle
            checked={form.advanced}
            onChange={(enabled) => dispatch({ type: "advanced/set", enabled })}
          />
        </div>

        {form.advanced ? (
          <div className="warning" id="advanced-warning" data-testid="advanced-warning">
            Advanced. Do not use these unless you know what you are doing.
          </div>
        ) : null}

        <AdvancedPanel
          form={form}
          dispatch={dispatch}
          entropy={entropy}
        />

        <GenerateButton
          busy={busy}
          disabled={generateDisabled}
          onClick={generate}
        />

        {generator.result ? (
          <MnemonicOutput
            phrase={generator.result.phrase}
            copied={copy.copied}
            onCopy={copy.copy}
          />
        ) : null}

        {generator.result?.addresses ? (
          <AddressList addresses={generator.result.addresses} />
        ) : null}

        {error ? <ErrorMessage message={error.message} /> : null}
      </main>

      <Footer />
    </div>
  );
}
