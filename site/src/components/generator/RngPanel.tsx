import type { Dispatch } from "react";
import type { GeneratorFormAction, RngForm, RngToggle, RngValueField } from "@/domain";
import type { EntropyPadController } from "@/features/generator/useEntropyPad";
import { PasswordField } from "@/components/ui/PasswordField";
import { TextAreaField } from "@/components/ui/TextAreaField";
import { Toggle } from "@/components/ui/Toggle";
import { EntropyPad } from "./EntropyPad";

interface RngPanelProps {
  form: RngForm;
  dispatch: Dispatch<GeneratorFormAction>;
  entropy: EntropyPadController;
}

export function RngPanel({
  form,
  dispatch,
  entropy,
}: RngPanelProps) {
  const toggle = (field: RngToggle, enabled: boolean) =>
    dispatch({ type: "rng/toggle", field, enabled });
  const value = (field: RngValueField, next: string) =>
    dispatch({ type: "rng/value", field, value: next });

  return (
    <div>
      <Toggle checked disabled label="OS RNG" hint="always on" />

      <Toggle
        id="use-mouse"
        testId="use-mouse"
        checked={form.mouse}
        onChange={(enabled) => toggle("mouse", enabled)}
        label="Mouse movement"
        hint="optional"
      />

      {form.mouse ? (
        <EntropyPad
          samples={entropy.samples}
          canvasRef={entropy.canvasRef}
          onPointerMove={entropy.handlePointerMove}
          onReset={entropy.reset}
        />
      ) : null}

      <Toggle
        id="use-hex"
        testId="use-hex"
        checked={form.useHex}
        onChange={(enabled) => toggle("hex", enabled)}
        label="HEX"
      />
      <TextAreaField
        id="rng-hex"
        testId="rng-hex"
        value={form.hex}
        onChange={(next) => value("hex", next)}
        placeholder="hex bytes"
        hidden={!form.useHex}
      />

      <Toggle
        id="use-base64"
        testId="use-base64"
        checked={form.useBase64}
        onChange={(enabled) => toggle("base64", enabled)}
        label="Base64"
      />
      <TextAreaField
        id="rng-base64"
        testId="rng-base64"
        value={form.base64}
        onChange={(next) => value("base64", next)}
        placeholder="base64 bytes"
        hidden={!form.useBase64}
      />

      <Toggle
        id="use-passphrase"
        testId="use-passphrase"
        checked={form.usePassphrase}
        onChange={(enabled) => toggle("passphrase", enabled)}
        label="Passphrase"
      />
      <PasswordField
        id="rng-passphrase"
        testId="rng-passphrase"
        value={form.passphrase}
        onChange={(next) => value("passphrase", next)}
        placeholder="passphrase"
        hidden={!form.usePassphrase}
      />
    </div>
  );
}
