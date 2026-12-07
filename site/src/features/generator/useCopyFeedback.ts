import { useCallback, useEffect, useRef, useState } from "react";
import { writeClipboard } from "@/infrastructure/clipboard";

export interface CopyFeedback {
  copied: boolean;
  copy: () => void;
}

export function useCopyFeedback(text: string): CopyFeedback {
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    setCopied(false);
    return () => {
      if (timer.current) clearTimeout(timer.current);
    };
  }, [text]);

  const copy = useCallback(() => {
    if (!text) return;

    void writeClipboard(text)
      .then(() => {
        setCopied(true);
        if (timer.current) clearTimeout(timer.current);
        timer.current = setTimeout(() => setCopied(false), 1200);
      })
      .catch((error: unknown) => {
        console.error("Clipboard write failed", error);
      });
  }, [text]);

  return { copied, copy };
}
