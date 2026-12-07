interface AdvancedToggleProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export function AdvancedToggle({ checked, onChange }: AdvancedToggleProps) {
  return (
    <label className="advanced-toggle" htmlFor="advanced-toggle">
      <input
        id="advanced-toggle"
        data-testid="advanced-toggle"
        type="checkbox"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
      Advanced
      <span className="mark" aria-hidden="true">
        !
      </span>
    </label>
  );
}
