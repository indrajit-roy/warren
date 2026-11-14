import { style } from "@vanilla-extract/css";
import { vars } from "./theme.css.ts";

export const list = style({ padding: 6 });

export const item = style({
  display: "flex",
  flexWrap: "wrap",
  alignItems: "baseline",
  gap: "2px 14px",
  padding: "7px 10px",
});

export const title = style({ flex: "1 1 12rem", fontWeight: 500, overflowWrap: "anywhere" });

/** The tag and the date of a release: quieter than the title. */
export const meta = style({ font: "inherit", fontSize: 12.5, color: vars.color.ink2 });
