/* derisk's theme, as store_theme() reads it from derisk's settings, put on
 * the document as losos-ds's --ls-* tokens, so losos-ds components and the
 * Store's own components draw in derisk's colours. */

import type { ThemeTokens } from "./types.ts";

export function applyTheme(tokens: ThemeTokens): void {
  const style = document.documentElement.style;
  const set = (name: string, value: string) => style.setProperty(name, value);
  set("--ls-bg", tokens.background);
  set("--ls-surface", tokens.card);
  set("--ls-surface-muted", tokens.muted);
  set("--ls-ink", tokens.foreground);
  set("--ls-ink-muted", tokens.mutedForeground);
  set("--ls-border", tokens.border);
  set("--ls-accent", tokens.primary);
  set("--ls-accent-strong", tokens.primary);
  set("--ls-accent-ink", tokens.primaryForeground);
  set("--ls-danger", tokens.destructive);
  set("--ls-danger-deep", tokens.destructive);
  set("--ls-danger-ink", tokens.destructiveForeground);
  set("--ls-hover", tokens.hover);
  set("--ls-secondary", tokens.secondary);
  set("--ls-ring", tokens.ring);
  set("--ls-field", tokens.field);
  set("--ls-radius-control", `${tokens.radius}px`);
  set("--ls-radius-card", `${tokens.radius + 2}px`);
  set("--ls-font", "Inter, sans-serif");
}
