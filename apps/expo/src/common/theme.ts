import { Platform, StyleSheet, useColorScheme } from "react-native";
import {
  darkColors,
  darkGlass,
  lightColors,
  lightGlass,
  type Colors,
  type Glass,
} from "@warren/core/tokens";

// Inject Figtree on web with its full weight range so browsers do not synthesize bold.
if (Platform.OS === "web") {
  const fontRule = document.createElement("style");
  fontRule.textContent =
    '@font-face{font-family:Figtree;src:url("/fonts/figtree.woff2") format("woff2");font-weight:300 900;font-display:swap}';
  document.head.append(fontRule);
}

// Figtree then system-ui on web: React Native Web's default font list fell back to Nimbus Sans on Linux.
export const uiFont = Platform.select({
  web: {
    fontFamily:
      'Figtree, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
  },
  default: {},
});

export function useColors(): Colors {
  return useColorScheme() === "dark" ? darkColors : lightColors;
}

export function useGlass(): Glass {
  return useColorScheme() === "dark" ? darkGlass : lightGlass;
}

export const shared = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  wrap: { flexWrap: "wrap" },
  grow: { flex: 1, minWidth: 0 },
  logo: { ...uiFont, fontSize: 18, fontWeight: "600", letterSpacing: -0.27 },
  name: { ...uiFont, fontSize: 15, fontWeight: "600", lineHeight: 21, letterSpacing: -0.075 },
  body: { ...uiFont, fontSize: 13.5 },
  small: { ...uiFont, fontSize: 13, lineHeight: 18 },
  action: { ...uiFont, fontSize: 13.5, fontWeight: "500" },
  input: {
    ...uiFont,
    flex: 1,
    minWidth: 0,
    height: 30,
    paddingHorizontal: 10,
    borderRadius: 8,
    fontSize: 13.5,
  },
});
