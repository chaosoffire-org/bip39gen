import { cn } from "@/components/ui/cn";
import { LinkButton } from "@/components/ui/LinkButton";

interface MnemonicOutputProps {
  phrase: string;
  copied: boolean;
  onCopy: () => void;
}

export function MnemonicOutput({
  phrase,
  copied,
  onCopy,
}: MnemonicOutputProps) {
  const words = phrase.trim() ? phrase.trim().split(/\s+/) : [];
  const columns = words.length === 24 ? "grid-cols-3" : "grid-cols-2";

  return (
    <div className="output" id="output">
      <div className="output-head">
        <span>Mnemonic</span>
        <LinkButton
          id="copy"
          data-testid="copy"
          disabled={!phrase}
          onClick={onCopy}
        >
          {copied ? "Copied" : "Copy"}
        </LinkButton>
      </div>
      <div
        id="mnemonic"
        className={cn("words", columns)}
        data-testid="mnemonic"
        data-count={String(words.length)}
        aria-live="polite"
      >
        {words.map((word, index) => (
          <span
            key={`${index}-${word}`}
            className="word mnemonic-word"
            data-index={String(index + 1)}
          >
            {word}
          </span>
        ))}
      </div>
    </div>
  );
}
