/**
 * The colours of the app, one set for the light theme and one for the dark theme. The Vite page
 * and the Expo app both read them, so the two pages cannot get different colours.
 *
 * @example
 * const colors = isDark ? darkColors : lightColors;
 * colors.ink; // "#1f2933" in the light theme
 */
export const lightColors = {
  bg: "#f4f5f7",
  surface: "#ffffff",
  inset: "#f6f7f9",
  fill: "#eef0f3",
  fillStrong: "#e4e7eb",
  ink: "#1f2933",
  ink2: "#55616d",
  ink3: "#8a95a1",
  accent: "#2b6fe0",
  onStrong: "#ffffff",
  up: "#128a52",
  warn: "#a96f0f",
  down: "#cf3f49",
  downBg: "#fcebec",
};
export type Colors = typeof lightColors;
export type ColorName = keyof Colors;

export const darkColors: Colors = {
  bg: "#0f1317",
  surface: "#171c22",
  inset: "#1c2229",
  fill: "#232a32",
  fillStrong: "#2d3640",
  ink: "#e4e8ec",
  ink2: "#a4aeb9",
  ink3: "#6c7783",
  accent: "#77abff",
  onStrong: "#0e141b",
  up: "#46cf90",
  warn: "#e2b250",
  down: "#f47c85",
  downBg: "#3a1d21",
};
