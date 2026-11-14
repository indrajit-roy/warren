import type { ColorName, Colors } from "@control-plane/core/tokens";
import { darkColors, lightColors } from "@control-plane/core/tokens";
import { createGlobalTheme, globalStyle } from "@vanilla-extract/css";

/**
 * Joins the light and the dark value of each shared colour into one CSS value. The browser picks
 * one of the two from the theme of the window.
 *
 * @example
 * themedColors().ink; // "light-dark(#1f2933, #e4e8ec)"
 */
function themedColors(): Colors {
  const themed = { ...lightColors };
  for (const name of Object.keys(lightColors) as ColorName[]) {
    themed[name] = `light-dark(${lightColors[name]}, ${darkColors[name]})`;
  }
  return themed;
}

/**
 * The design tokens of the app as CSS variables. A wrong token name is a type error.
 *
 * @example
 * style({ color: vars.color.ink2, background: vars.color.surface });
 */
export const vars = createGlobalTheme(":root", { color: themedColors() });

globalStyle(":root", {
  colorScheme: "light dark",
  font: '13px/1.5 "Geist Variable", system-ui, -apple-system, "Segoe UI", sans-serif',
  fontVariantNumeric: "tabular-nums",
  color: vars.color.ink,
  background: vars.color.bg,
});

globalStyle("*", {
  boxSizing: "border-box",
  "@media": { "(prefers-reduced-motion: reduce)": { transition: "none !important" } },
});

globalStyle("body", { margin: 0, background: vars.color.bg });

globalStyle("h1, h2, h3, p, dl, dd, ul", { margin: 0, padding: 0 });
globalStyle("ul", { listStyle: "none" });
globalStyle("h1, h2, h3", { fontSize: "inherit", fontWeight: 600, letterSpacing: "-0.01em" });
globalStyle("h2", { fontSize: 16 });

globalStyle("button, input", { font: "inherit", color: "inherit" });
globalStyle("button", { padding: 0, border: 0, background: "none", cursor: "pointer" });
globalStyle("button:disabled", { cursor: "default", opacity: 0.6 });
globalStyle(":focus-visible", { outline: `2px solid ${vars.color.accent}`, outlineOffset: 2 });

// Messages get their look from their role, so each one is also correct for a screen reader.
globalStyle('[role="status"]', { fontSize: 12, color: vars.color.ink3 });
globalStyle('[role="alert"]', {
  marginBottom: 12,
  padding: "7px 12px",
  borderRadius: 8,
  fontSize: 12.5,
  fontWeight: 500,
  color: vars.color.down,
  background: vars.color.downBg,
});
