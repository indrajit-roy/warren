import { createGlobalTheme, globalStyle } from "@vanilla-extract/css";

/**
 * The design tokens of the app. Each colour has a light and a dark value, and the browser picks
 * one from the theme of the window. A wrong token name is a type error.
 *
 * @example
 * style({ color: vars.color.ink2, background: vars.color.surface });
 */
export const vars = createGlobalTheme(":root", {
  color: {
    bg: "light-dark(#f4f5f7, #0f1317)",
    surface: "light-dark(#ffffff, #171c22)",
    inset: "light-dark(#f6f7f9, #1c2229)",
    fill: "light-dark(#eef0f3, #232a32)",
    fillStrong: "light-dark(#e4e7eb, #2d3640)",
    ink: "light-dark(#1f2933, #e4e8ec)",
    ink2: "light-dark(#55616d, #a4aeb9)",
    ink3: "light-dark(#8a95a1, #6c7783)",
    accent: "light-dark(#2b6fe0, #77abff)",
    onStrong: "light-dark(#ffffff, #0e141b)",
    up: "light-dark(#128a52, #46cf90)",
    warn: "light-dark(#a96f0f, #e2b250)",
    down: "light-dark(#cf3f49, #f47c85)",
    downBg: "light-dark(#fcebec, #3a1d21)",
  },
});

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
