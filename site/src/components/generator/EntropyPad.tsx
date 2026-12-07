import type { PointerEvent as ReactPointerEvent, RefObject } from "react";
import type { EntropySample } from "@/domain";
import { LinkButton } from "@/components/ui/LinkButton";

interface EntropyPadProps {
  samples: readonly EntropySample[];
  canvasRef: RefObject<HTMLCanvasElement | null>;
  onPointerMove: (event: ReactPointerEvent<HTMLCanvasElement>) => void;
  onReset: () => void;
}

export function EntropyPad({
  samples,
  canvasRef,
  onPointerMove,
  onReset,
}: EntropyPadProps) {
  return (
    <div className="pad" id="mouse-pad-wrap">
      <canvas
        ref={canvasRef}
        id="entropy-pad"
        data-testid="entropy-pad"
        onPointerMove={onPointerMove}
      />
      <div className="pad-info">
        <span id="entropy-status" data-testid="entropy-status">
          {samples.length} samples
        </span>
        <LinkButton
          id="entropy-reset"
          data-testid="entropy-reset"
          onClick={onReset}
        >
          Reset
        </LinkButton>
      </div>
    </div>
  );
}
