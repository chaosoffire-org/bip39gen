import type { Dispatch } from "react";
import type {
  DeterministicForm,
  DeterministicValueField,
  GeneratorFormAction,
  HybridValueField,
} from "@/domain";
import { DETERMINISTIC_SOURCES } from "@/config/generator";
import { PasswordField } from "@/components/ui/PasswordField";
import { RadioGroup } from "@/components/ui/RadioGroup";
import { TextAreaField } from "@/components/ui/TextAreaField";

interface DeterministicPanelProps {
  form: DeterministicForm;
  dispatch: Dispatch<GeneratorFormAction>;
}

export function DeterministicPanel({
  form,
  dispatch,
}: DeterministicPanelProps) {
  const value = (field: DeterministicValueField, next: string) =>
    dispatch({ type: "deterministic/value", field, value: next });
  const hybrid = (field: HybridValueField, next: string) =>
    dispatch({ type: "hybrid/value", field, value: next });

  return (
    <div>
      <p className="warning" data-testid="det-warning">
        Deterministic. Anyone who knows these inputs can reproduce the mnemonic.
      </p>

      <RadioGroup
        name="det"
        label="Deterministic source"
        value={form.source}
        options={DETERMINISTIC_SOURCES}
        onChange={(source) => dispatch({ type: "deterministic/source", source })}
      />

      <TextAreaField
        id="det-base64-input"
        testId="det-base64-input"
        value={form.base64}
        onChange={(next) => value("base64", next)}
        placeholder="base64 (16 or 32 bytes)"
        hidden={form.source !== "base64"}
      />
      <TextAreaField
        id="det-hex-input"
        testId="det-hex-input"
        value={form.hex}
        onChange={(next) => value("hex", next)}
        placeholder="hex (16 or 32 bytes)"
        hidden={form.source !== "hex"}
      />
      <PasswordField
        id="det-passphrase-input"
        testId="det-passphrase-input"
        value={form.passphrase}
        onChange={(next) => value("passphrase", next)}
        placeholder="passphrase"
        hidden={form.source !== "passphrase"}
      />

      <div
        className="hybrid"
        id="det-hybrid-fields"
        hidden={form.source !== "hybrid"}
      >
        <TextAreaField
          id="det-hybrid-base64"
          testId="det-hybrid-base64"
          value={form.hybrid.base64}
          onChange={(next) => hybrid("base64", next)}
          placeholder="Base64"
        />
        <TextAreaField
          id="det-hybrid-hex"
          testId="det-hybrid-hex"
          value={form.hybrid.hex}
          onChange={(next) => hybrid("hex", next)}
          placeholder="HEX"
        />
        <PasswordField
          id="det-hybrid-passphrase"
          testId="det-hybrid-passphrase"
          value={form.hybrid.passphrase}
          onChange={(next) => hybrid("passphrase", next)}
          placeholder="Passphrase"
        />
      </div>
    </div>
  );
}
