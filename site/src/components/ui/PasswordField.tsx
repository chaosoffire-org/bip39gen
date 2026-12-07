import { cn } from "./cn";

interface PasswordFieldProps {
  id?: string;
  testId?: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  hidden?: boolean;
  className?: string;
}

export function PasswordField({
  id,
  testId,
  value,
  onChange,
  placeholder,
  hidden,
  className,
}: PasswordFieldProps) {
  return (
    <input
      id={id}
      data-testid={testId}
      className={cn("field", className)}
      type="password"
      value={value}
      hidden={hidden}
      autoComplete="off"
      placeholder={placeholder}
      aria-label={placeholder}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}
