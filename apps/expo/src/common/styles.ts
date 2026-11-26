import { Platform, StyleSheet } from "react-native";

// The web view loads Figtree, the font of the brand, from the files of the app. The rule gives
// the weight range of the file, so the browser does not make a false bold.
if (Platform.OS === "web") {
  const fontRule = document.createElement("style");
  fontRule.textContent =
    '@font-face{font-family:Figtree;src:url("/fonts/figtree.woff2") format("woff2");font-weight:300 900;font-display:swap}';
  document.head.append(fontRule);
}

/**
 * The font of all text. Spread it into each text style.
 *
 * On the web it is Figtree, then `system-ui`, the system font of the web view: San Francisco in
 * the WebKit of macOS, and the GNOME font (for example "Ubuntu Sans") in WebKitGTK on Linux. The
 * default list of React Native Web starts with Mac and Windows fonts, so Linux fell back to
 * Nimbus Sans, whose heights put labels too high in their buttons. Native builds keep their own
 * system font.
 *
 * @example
 * StyleSheet.create({ note: { ...uiFont, fontSize: 13 } });
 */
export const uiFont = Platform.select({
  web: {
    fontFamily:
      'Figtree, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
  },
  default: {},
});

/** The layout and text styles that more than one file uses. */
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
