interface GenerateButtonProps {
  busy: boolean;
  disabled: boolean;
  onClick: () => void;
}

export function GenerateButton({
  busy,
  disabled,
  onClick,
}: GenerateButtonProps) {
  return (
    <button
      type="button"
      id="generate"
      data-testid="generate"
      className="primary"
      disabled={disabled}
      onClick={onClick}
    >
      {busy ? "Generating…" : "Generate"}
    </button>
  );
}
