// Brand colours for light and dark themes (`brand/README.md`). `ink3` is for marks/edges only, not readable text.
export const lightColors = {
  bg: "#faf8f3",
  hover: "rgba(12, 29, 94, 0.05)",
  fill: "#f0ece1",
  fillStrong: "#dcd8cc",
  title: "#0c1d5e",
  ink: "#27314f",
  ink2: "#5a6485",
  ink3: "#8089a3",
  accent: "#16308a",
  onStrong: "#eaf0ff",
  up: "#0f7a48",
  upTrack: "#1a9a5d",
  warn: "#8f5d08",
  warnTrack: "#d49a1f",
  down: "#c0343f",
  downBg: "#f8e7e5",
  sky: "#dce5f9",
  menu: "#fffefb",
  menuShadow: "0 10px 28px rgba(12, 29, 94, 0.14), 0 0 0 0.5px rgba(12, 29, 94, 0.08)",
};
export type Colors = typeof lightColors;

export const darkColors: Colors = {
  bg: "#0b0f1f",
  hover: "rgba(211, 225, 255, 0.06)",
  fill: "#242b45",
  fillStrong: "#2a3048",
  title: "#eef2ff",
  ink: "#d9deee",
  ink2: "#9aa3bf",
  ink3: "#6c7592",
  accent: "#9db8ff",
  onStrong: "#0a1030",
  up: "#46cf90",
  upTrack: "#2fb877",
  warn: "#e2b250",
  warnTrack: "#c9972f",
  down: "#f47c85",
  downBg: "#33161d",
  sky: "#141b38",
  menu: "#1c2238",
  menuShadow: "0 12px 30px rgba(0, 0, 0, 0.5), inset 0 0 0 0.5px rgba(255, 255, 255, 0.08)",
};

// Liquid glass surface for the profile list: inner rim light only, no outline or drop shadow.
export const lightGlass = {
  backgroundImage:
    "linear-gradient(135deg, rgba(255, 255, 255, 0.7), rgba(255, 255, 255, 0.2) 48%, rgba(255, 255, 255, 0.45))",
  boxShadow:
    "inset 1.5px 1.5px 1px -0.5px #ffffff, inset -1px -1px 1px -0.5px rgba(255, 255, 255, 0.7), inset 0 0 0 1px rgba(255, 255, 255, 0.4), inset 0 -10px 16px -12px #dce5f9",
};
export type Glass = typeof lightGlass;

export const darkGlass: Glass = {
  backgroundImage:
    "linear-gradient(135deg, rgba(255, 255, 255, 0.09), rgba(255, 255, 255, 0.025) 48%, rgba(255, 255, 255, 0.06))",
  boxShadow:
    "inset 1px 1px 0.5px -0.5px rgba(255, 255, 255, 0.32), inset 0 0 0 1px rgba(255, 255, 255, 0.05), inset 0 -10px 16px -12px rgba(91, 140, 255, 0.3)",
};
