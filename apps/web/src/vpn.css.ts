import { keyframes, style, styleVariants } from "@vanilla-extract/css";
import { vars } from "./theme.css.ts";
import { dotted, hint } from "./ui.css.ts";

const narrow = "(max-width: 560px)";
const oneLine = { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } as const;

/**
 * Opens and closes its content with a slide and a fade. The content stays in the page, so the
 * caller sets `inert` on a closed one to keep the keyboard out.
 *
 * @example
 * <div className={isOpen ? reveal.open : reveal.closed} inert={!isOpen}>
 *   <div className={revealContent}>…</div>
 * </div>
 */
const revealBase = style({
  display: "grid",
  transition: "grid-template-rows 0.32s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.2s",
  "@media": { "(prefers-reduced-motion: reduce)": { transition: "none" } },
});
export const reveal = styleVariants({
  closed: [revealBase, { gridTemplateRows: "0fr", opacity: 0 }],
  open: [revealBase, { gridTemplateRows: "1fr", opacity: 1 }],
});
export const revealContent = style({
  minHeight: 0,
  overflow: "hidden",
  transition: "transform 0.32s cubic-bezier(0.2, 0.8, 0.2, 1)",
  selectors: { [`${reveal.closed} > &`]: { transform: "translateY(-8px)" } },
  "@media": { "(prefers-reduced-motion: reduce)": { transition: "none" } },
});

/*
 * The "add a profile" block: one line for each way to add, with the same label column as the
 * details of a profile.
 */
export const addBar = style({
  display: "grid",
  gridTemplateColumns: "96px minmax(0, 1fr)",
  gap: "12px 12px",
  marginBottom: 12,
  padding: "12px 16px",
  fontSize: 12.5,
  "@media": { [narrow]: { gridTemplateColumns: "1fr", gap: 2 } },
});
export const addForm = style({ display: "flex", gap: 6 });
export const addHint = style([hint, { marginTop: 6 }]);

/* The profile list: one surface, with no lines between the rows. */
export const list = style({ padding: 6 });
export const listNote = style({
  padding: "24px 12px",
  textAlign: "center",
  color: vars.color.ink3,
});

const grid = style({
  display: "grid",
  gridTemplateColumns: "minmax(0, 1fr) 120px 100px 32px 20px",
  alignItems: "center",
  columnGap: 14,
  padding: "0 10px",
  "@media": { [narrow]: { gridTemplateColumns: "minmax(0, 1fr) auto 32px 20px", columnGap: 10 } },
});

export const columns = style([grid, { height: 26, fontSize: 11.5, color: vars.color.ink3 }]);

/**
 * One profile: its row and, when open, its details. The grey block shows only with the pointer
 * over the profile, or while the keyboard is in it. An open profile has no grey of its own.
 */
export const profile = style({
  borderRadius: 7,
  transition: "background 0.15s",
  selectors: { "&:hover, &:focus-within": { background: vars.color.inset } },
});

export const row = style([grid, { minHeight: 42, cursor: "pointer" }]);

export const wideOnly = style({ "@media": { [narrow]: { display: "none" } } });

export const who = style({ minWidth: 0 });
export const name = style([oneLine, { fontWeight: 500 }]);
export const reason = style([oneLine, { fontSize: 12, color: vars.color.down }]);

const statusBase = style([dotted, { fontSize: 12.5 }]);

/**
 * The status text of a profile. One colour has one meaning in the whole app.
 *
 * @example
 * <span className={status[profile.status.kind]}>Connected</span>
 */
export const status = styleVariants({
  off: [statusBase, { color: vars.color.ink3 }],
  connecting: [statusBase, { color: vars.color.warn }],
  connected: [statusBase, { color: vars.color.up }],
  failed: [statusBase, { color: vars.color.down }],
});

export const dns = style([oneLine, wideOnly, { fontSize: 12.5, color: vars.color.ink2 }]);

/** How far the knob of the connect switch moves, in pixels. The page script needs it too. */
export const knobTravel = 14;
const knobSize = 14;
const overshoot = "cubic-bezier(0.3, 1.3, 0.5, 1)";

const switchBase = style({
  position: "relative",
  width: 32,
  height: 18,
  borderRadius: 999,
  transition: "background 0.3s",
});

const shake = keyframes({
  "25%": { transform: "translateX(-3px)" },
  "50%": { transform: "translateX(2px)" },
  "75%": { transform: "translateX(-1px)" },
});
const failFade = keyframes({
  "0%, 70%": { background: vars.color.down },
  "100%": { background: vars.color.fillStrong },
});

/**
 * The connect switch. `busy` is the amber look while the tunnel comes up. `failed` is red for
 * a moment and shakes one time, then it looks the same as `off`.
 */
export const connectSwitch = styleVariants({
  off: [switchBase, { background: vars.color.fillStrong }],
  busy: [switchBase, { background: vars.color.warn }],
  on: [switchBase, { background: vars.color.up }],
  failed: [
    switchBase,
    {
      background: vars.color.fillStrong,
      animation: `${failFade} 1.6s ease-out, ${shake} 0.36s 0.26s`,
    },
  ],
});

/**
 * The white knob of the connect switch. It grows a little under the pointer and becomes a
 * short pill when pressed. An "on" knob moves left by the same amount, so it stays in the track.
 */
export const switchKnob = style({
  position: "absolute",
  top: 2,
  left: 2,
  width: knobSize,
  height: knobSize,
  borderRadius: 999,
  background: "#ffffff",
  boxShadow: "0 1px 2px rgb(0 0 0 / 25%)",
  transition: `transform 0.4s ${overshoot}, width 0.2s ${overshoot}`,
  selectors: {
    [`${switchBase}[aria-checked="true"] &`]: { transform: `translateX(${knobTravel}px)` },
    [`${switchBase}:hover &`]: { width: knobSize + 2 },
    [`${switchBase}[aria-checked="true"]:hover &`]: {
      transform: `translateX(${knobTravel - 2}px)`,
    },
    [`${switchBase}:active &`]: { width: knobSize + 5 },
    [`${switchBase}[aria-checked="true"]:active &`]: {
      transform: `translateX(${knobTravel - 5}px)`,
    },
  },
});

/** The small arrow that opens and closes the details of a profile. */
export const detailToggle = style({
  width: 20,
  height: 20,
  "::before": {
    content: '""',
    display: "block",
    width: 6,
    height: 6,
    margin: "0 auto",
    borderRight: `1.5px solid ${vars.color.ink3}`,
    borderBottom: `1.5px solid ${vars.color.ink3}`,
    transform: "rotate(-45deg)",
    transition: "transform 0.15s",
  },
  selectors: { '&[aria-expanded="true"]::before': { transform: "rotate(45deg)" } },
});

/* The open part of a profile. It belongs to the row above it. */
export const detail = style({
  display: "grid",
  gridTemplateColumns: "96px minmax(0, 1fr)",
  gap: "12px 12px",
  padding: "6px 10px 12px",
  fontSize: 12.5,
  "@media": { [narrow]: { gridTemplateColumns: "1fr", gap: 2 } },
});
/* Each line of the details is 28 high, so a label is level with the first line of its value. */
export const term = style({
  lineHeight: "28px",
  color: vars.color.ink3,
  "@media": { [narrow]: { marginTop: 6 } },
});
export const value = style({
  minWidth: 0,
  minHeight: 28,
  padding: "4px 0",
  lineHeight: "20px",
  color: vars.color.ink2,
});
export const faint = style({ color: vars.color.ink3 });
/** For a text button after a sentence. `&&` makes it stronger than the margin of the button. */
export const afterText = style({ selectors: { "&&": { margin: "-2px -6px -2px 8px" } } });
export const warnings = style({ color: vars.color.down });

export const acts = style({
  display: "flex",
  flexWrap: "wrap",
  alignItems: "center",
  gap: "6px 14px",
  padding: 0,
});

/* The domain editor. It shows only after a click on "Edit". */
export const editor = style({ display: "grid", gap: 8, maxWidth: 380, margin: "-4px 0" });
export const domain = style({
  display: "flex",
  alignItems: "center",
  gap: 8,
  minHeight: 28,
  color: vars.color.ink,
});
export const domainLabel = style({
  display: "flex",
  flex: 1,
  alignItems: "center",
  gap: 8,
  minWidth: 0,
  minHeight: 28,
  cursor: "pointer",
});

/**
 * A small check box that turns one domain on or off. A switch is too large for a dense list.
 * It is a real `<input type="checkbox">`, drawn by this style.
 */
export const checkbox = style({
  appearance: "none",
  display: "grid",
  flex: "none",
  placeContent: "center",
  width: 16,
  height: 16,
  margin: 0,
  border: `1.5px solid ${vars.color.ink3}`,
  borderRadius: 5,
  cursor: "pointer",
  transition: "background 0.16s, border-color 0.16s, transform 0.12s",
  // Two sides of a small box, turned 45 degrees, make the check mark.
  "::after": {
    content: '""',
    width: 4,
    height: 8,
    marginTop: -2,
    borderRight: `1.75px solid ${vars.color.onStrong}`,
    borderBottom: `1.75px solid ${vars.color.onStrong}`,
    transform: "rotate(45deg) scale(0)",
    transition: `transform 0.2s ${overshoot}`,
  },
  selectors: {
    "&:hover": { borderColor: vars.color.ink2 },
    "&:active": { transform: "scale(0.88)" },
    "&:checked": { borderColor: vars.color.accent, background: vars.color.accent },
    "&:checked::after": { transform: "rotate(45deg) scale(1)" },
  },
});
/** The name of a domain. It is faint when its check box is off. */
export const domainName = style({
  overflowWrap: "anywhere",
  transition: "color 0.16s",
  selectors: { [`${checkbox}:not(:checked) + &`]: { color: vars.color.ink3 } },
});
export const tag = style({ fontSize: 11.5, color: vars.color.ink3 });
export const addDomain = style({ display: "flex", gap: 6 });
