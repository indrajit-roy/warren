import { keyframes, style, styleVariants } from "@vanilla-extract/css";
import { vars } from "./theme.css.ts";
import { dotted, hint } from "./ui.css.ts";

const narrow = "(max-width: 560px)";
const oneLine = { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } as const;

/* The "add a profile" bar: the link field, then the file button, in one line. */
export const addBar = style({
  display: "flex",
  flexWrap: "wrap",
  alignItems: "center",
  gap: 8,
  marginBottom: 12,
  padding: 12,
});
export const addForm = style({ display: "flex", flex: "1 1 300px", gap: 6 });
export const addHint = style([hint, { flexBasis: "100%" }]);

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

const rowBase = style([grid, { minHeight: 42, cursor: "pointer" }]);

/** The row of a profile. An open row joins the details block below it. */
export const row = styleVariants({
  closed: [rowBase, { borderRadius: 7, ":hover": { background: vars.color.inset } }],
  open: [rowBase, { borderRadius: "7px 7px 0 0", background: vars.color.inset }],
});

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

/* The open part of a profile: one quiet block that belongs to its row. */
export const detail = style({
  display: "grid",
  gridTemplateColumns: "96px minmax(0, 1fr)",
  gap: "6px 12px",
  marginBottom: 6,
  padding: "4px 10px 12px",
  borderRadius: "0 0 7px 7px",
  fontSize: 12.5,
  background: vars.color.inset,
  "@media": { [narrow]: { gridTemplateColumns: "1fr", gap: 2 } },
});
export const term = style({
  color: vars.color.ink3,
  "@media": { [narrow]: { marginTop: 6 } },
});
export const value = style({ minWidth: 0, color: vars.color.ink2 });
export const faint = style({ color: vars.color.ink3 });
export const afterText = style({ marginLeft: 8 });
export const warnings = style({ color: vars.color.down });

export const acts = style({
  display: "flex",
  flexWrap: "wrap",
  alignItems: "center",
  gap: "6px 12px",
});

/* The domain editor. It shows only after a click on "Edit". */
export const editor = style({ display: "grid", gap: 2, maxWidth: 380 });
export const domain = style({
  display: "flex",
  alignItems: "center",
  gap: 8,
  minHeight: 24,
  color: vars.color.ink,
});
export const domainLabel = style({
  display: "flex",
  flex: 1,
  alignItems: "center",
  gap: 8,
  minWidth: 0,
  cursor: "pointer",
});
export const domainName = style({ overflowWrap: "anywhere" });
/** A domain of the user has no checkbox, so it gets the same left space. */
export const ownDomainName = style([domainName, { flex: 1, minWidth: 0, paddingLeft: 21 }]);
export const checkbox = style({ width: 13, height: 13, margin: 0, accentColor: vars.color.accent });
export const tag = style({ fontSize: 11.5, color: vars.color.ink3 });
export const addDomain = style({ display: "flex", gap: 6, margin: "4px 0 2px" });
