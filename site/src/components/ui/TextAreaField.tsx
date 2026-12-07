import { cn } from "./cn";

interface TextAreaFieldProps {
  id?: string;
  testId?: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  rows?: number;
  hidden?: boolean;
  className?: string;
}

export function TextAreaField({
  id,
  testId,
  value,
  onChange,
  placeholder,
  rows = 2,
  hidden,
  className,
}: TextAreaFieldProps) {
  return (
    <textarea
      id={id}
      data-testid={testId}
      className={cn("field", className)}
      value={value}
      rows={rows}
      hidden={hidden}
      spellCheck={false}
      placeholder={placeholder}
      aria-label={placeholder}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}
