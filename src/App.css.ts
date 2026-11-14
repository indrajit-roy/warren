import { style, styleVariants } from "@vanilla-extract/css";
import { vars } from "./theme.css.ts";
import { dotted } from "./ui.css.ts";

export const app = style({ maxWidth: 760, margin: "0 auto", padding: "0 16px 16px" });

export const bar = style({ display: "flex", alignItems: "center", gap: 20, height: 48 });

export const tabs = style({ display: "flex", gap: 14 });

export const tab = style({
  fontWeight: 500,
  color: vars.color.ink3,
  selectors: {
    "&:hover": { color: vars.color.ink2 },
    '&[aria-selected="true"]': { color: vars.color.ink },
  },
});

const healthBase = style([
  dotted,
  { fontSize: 12, "@media": { "(max-width: 560px)": { display: "none" } } },
]);

/** The "1 of 3 connected" text of the top bar. It is green when one profile or more is up. */
export const health = styleVariants({
  up: [healthBase, { color: vars.color.up }],
  idle: [healthBase, { color: vars.color.ink3 }],
});

export const themeToggle = style({
  width: 24,
  height: 24,
  borderRadius: 6,
  color: vars.color.ink3,
  "::before": { content: '"◐"' },
  selectors: { "&:hover:not(:disabled)": { color: vars.color.ink, background: vars.color.fill } },
});
