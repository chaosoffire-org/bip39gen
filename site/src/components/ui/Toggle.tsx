import type { ReactNode } from "react";
import { cn } from "./cn";

interface ToggleProps {
  id?: string;
  testId?: string;
  checked: boolean;
  onChange?: (checked: boolean) => void;
  label: ReactNode;
  hint?: ReactNode;
  disabled?: boolean;
  className?: string;
}

export function Toggle({
  id,
  testId,
  checked,
  onChange,
  label,
  hint,
  disabled,
  className,
}: ToggleProps) {
  return (
    <label className={cn("check", className)} htmlFor={id}>
      <input
        id={id}
        data-testid={testId}
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange?.(event.target.checked)}
      />
      <span>
        {label}
        {hint ? <span className="muted"> {hint}</span> : null}
      </span>
    </label>
  );
}
