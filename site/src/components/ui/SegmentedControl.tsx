import type { ReactNode } from "react";
import { cn } from "./cn";

export interface SegmentOption<T extends string | number> {
  value: T;
  label: ReactNode;
  testId?: string;
  data?: Record<string, string>;
}

interface SegmentedControlProps<T extends string | number> {
  label: string;
  value: T;
  options: readonly SegmentOption<T>[];
  onChange: (value: T) => void;
  dataRole?: string;
  className?: string;
}

export function SegmentedControl<T extends string | number>({
  label,
  value,
  options,
  onChange,
  dataRole,
  className,
}: SegmentedControlProps<T>) {
  return (
    <div
      className={cn("segmented", className)}
      data-role={dataRole}
      role="group"
      aria-label={label}
    >
      {options.map((option) => (
        <button
          key={String(option.value)}
          type="button"
          className="segmented-button"
          aria-pressed={option.value === value}
          data-testid={option.testId}
          {...option.data}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
