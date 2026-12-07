import { SITE } from "@/config/site";
import type { WasmStatus } from "@/domain";
import { StatusBadge } from "@/components/ui/StatusBadge";

export function Header({ status }: { status: WasmStatus }) {
  return (
    <header className="flex items-center justify-between gap-4 border-b border-line pb-[22px]">
      <div className="flex items-center gap-3">
        <span className="brand-mark" aria-hidden="true">
          {SITE.brand}
        </span>
        <h1>{SITE.title}</h1>
      </div>
      <StatusBadge status={status} />
    </header>
  );
}
