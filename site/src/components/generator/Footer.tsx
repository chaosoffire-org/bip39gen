import { SITE } from "@/config/site";

export function Footer() {
  return (
    <footer className="foot">
      <span>{SITE.footer}</span>
      <span>
        {SITE.inspiration.prefix}{" "}
        <a href={SITE.inspiration.href} target="_blank" rel="noreferrer">
          {SITE.inspiration.label}
        </a>
        .
      </span>
    </footer>
  );
}
