import { style, styleVariants } from "@vanilla-extract/css";
import { vars } from "./theme.css.ts";

const buttonBase = style({
  height: 28,
  padding: "0 12px",
  borderRadius: 7,
  fontWeight: 500,
  whiteSpace: "nowrap",
});

const brighterOnHover = { "&:hover:not(:disabled)": { filter: "brightness(1.08)" } };

/**
 * The filled buttons. `onInset` is for a button that sits on a soft grey block.
 *
 * @example
 * <button className={button.accent}>Add profile</button>
 */
export const button = styleVariants({
  fill: [
    buttonBase,
    {
      background: vars.color.fill,
      selectors: { "&:hover:not(:disabled)": { background: vars.color.fillStrong } },
    },
  ],
  onInset: [buttonBase, { background: vars.color.surface }],
  accent: [
    buttonBase,
    { color: vars.color.onStrong, background: vars.color.accent, selectors: brighterOnHover },
  ],
  danger: [
    buttonBase,
    { color: vars.color.onStrong, background: vars.color.down, selectors: brighterOnHover },
  ],
});

/** Makes a filled button a little lower, for a button inside a line of text. */
export const compact = style({ height: 24 });

const textButtonBase = style({
  fontSize: 12,
  fontWeight: 500,
  selectors: { "&:hover:not(:disabled)": { textDecoration: "underline" } },
});

/** Buttons that look like quiet text. */
export const textButton = styleVariants({
  quiet: [textButtonBase, { color: vars.color.ink2 }],
  accent: [textButtonBase, { color: vars.color.accent }],
  danger: [textButtonBase, { color: vars.color.down }],
});

const textInputBase = style({
  flex: 1,
  height: 28,
  minWidth: 0,
  padding: "0 10px",
  border: 0,
  borderRadius: 7,
  "::placeholder": { color: vars.color.ink3 },
});

/** Text fields with a fill and no border. `onInset` is for a field on a soft grey block. */
export const textInput = styleVariants({
  fill: [textInputBase, { background: vars.color.fill }],
  onInset: [textInputBase, { background: vars.color.surface }],
});

/** Puts a small round dot before the text, in the colour of the text. */
export const dotted = style({
  "::before": {
    content: '""',
    display: "inline-block",
    width: 7,
    height: 7,
    marginRight: 7,
    borderRadius: "50%",
    background: "currentColor",
  },
});

/** Hides text from the eye but keeps it for a screen reader. */
export const visuallyHidden = style({
  position: "absolute",
  width: 1,
  height: 1,
  overflow: "hidden",
  clipPath: "inset(50%)",
  whiteSpace: "nowrap",
});

export const hint = style({ fontSize: 12, color: vars.color.ink3 });
export const spacer = style({ flex: 1 });
export const surface = style({ borderRadius: 10, background: vars.color.surface });

/** The title line of a page: the heading, then the main action on the right. */
export const pageHead = style({
  display: "flex",
  alignItems: "center",
  gap: 10,
  minHeight: 28,
  margin: "8px 0 12px",
});

export const foot = style([hint, { margin: "12px 2px 0" }]);
