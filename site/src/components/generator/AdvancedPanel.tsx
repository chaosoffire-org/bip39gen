import type { Dispatch } from "react";
import type { GeneratorForm, GeneratorFormAction } from "@/domain";
import { SegmentedControl } from "@/components/ui/SegmentedControl";
import { DeterministicPanel } from "./DeterministicPanel";
import { RngPanel } from "./RngPanel";
import type { EntropyPadController } from "@/features/generator/useEntropyPad";

interface AdvancedPanelProps {
  form: GeneratorForm;
  dispatch: Dispatch<GeneratorFormAction>;
  entropy: EntropyPadController;
}

export function AdvancedPanel({
  form,
  dispatch,
  entropy,
}: AdvancedPanelProps) {
  return (
    <section
      id="advanced-panel"
      className="advanced"
      hidden={!form.advanced}
      aria-label="Advanced options"
    >
      <SegmentedControl
        label="Mode"
        dataRole="mode"
        className="mode"
        value={form.mode}
        options={[
          { value: "rng", label: "RNG", testId: "mode-rng" },
          { value: "deterministic", label: "Deterministic", testId: "mode-det" },
        ]}
        onChange={(mode) => dispatch({ type: "mode/set", mode })}
      />

      <div data-mode-panel="rng" hidden={form.mode !== "rng"}>
        <RngPanel
          form={form.rng}
          dispatch={dispatch}
          entropy={entropy}
        />
      </div>

      <div data-mode-panel="det" hidden={form.mode !== "deterministic"}>
        <DeterministicPanel form={form.deterministic} dispatch={dispatch} />
      </div>
    </section>
  );
}
