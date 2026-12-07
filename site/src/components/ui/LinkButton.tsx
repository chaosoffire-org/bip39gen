import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cn } from "./cn";

interface LinkButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  children: ReactNode;
}

export function LinkButton({ children, className, type = "button", ...props }: LinkButtonProps) {
  return (
    <button type={type} className={cn("link", className)} {...props}>
      {children}
    </button>
  );
}
