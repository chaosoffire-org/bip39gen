import type { WasmStatus } from "@/domain";
import { cn } from "./cn";

const STATUS: Record<WasmStatus, { label: string; tone: string; dot: string }> = {
  loading: {
    label: "loading…",
    tone: "text-faint",
    dot: "bg-warn",
  },
  ready: {
    label: "ready",
    tone: "text-accent",
    dot: "bg-accent shadow-[0_0_8px_rgba(94,234,212,0.6)]",
  },
  error: {
    label: "failed",
    tone: "text-danger",
    dot: "bg-danger",
  },
};

export function StatusBadge({ status }: { status: WasmStatus }) {
  const value = STATUS[status];
  return (
    <span
      className={cn(
        "inline-flex items-center gap-[7px] rounded-full border border-line px-2.5 py-1.5 font-mono text-[10px] uppercase tracking-[0.1em] max-[520px]:text-[9px]",
        value.tone,
      )}
      data-state={status}
      data-testid="wasm-status"
      role="status"
    >
      <span className={cn("size-1.5 rounded-full", value.dot)} aria-hidden="true" />
      {value.label}
    </span>
  );
}
