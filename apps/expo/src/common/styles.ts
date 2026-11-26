import { Platform, StyleSheet } from "react-native";

/**
 * The font of all text. Spread it into each text style.
 *
 * On the web it starts with `system-ui`, the system font of the web view: San Francisco in the
 * WebKit of macOS, and the GNOME font (for example "Ubuntu Sans") in WebKitGTK on Linux. The
 * default list of React Native Web starts with Mac and Windows fonts, so Linux fell back to
 * Nimbus Sans, whose heights put labels too high in their buttons. Native builds keep their own
 * system font.
 *
 * @example
 * StyleSheet.create({ note: { ...uiFont, fontSize: 12 } });
 */
export const uiFont = Platform.select({
  web: {
    fontFamily: 'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
  },
  default: {},
});

/** The layout and text styles that more than one file uses. */
export const shared = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  wrap: { flexWrap: "wrap" },
  grow: { flex: 1, minWidth: 0 },
  title: { ...uiFont, fontSize: 16, fontWeight: "600" },
  name: { ...uiFont, fontSize: 13, fontWeight: "500" },
  body: { ...uiFont, fontSize: 12.5 },
  small: { ...uiFont, fontSize: 12, fontWeight: "500" },
  input: {
    ...uiFont,
    flex: 1,
    minWidth: 0,
    height: 28,
    paddingHorizontal: 10,
    borderRadius: 7,
    fontSize: 13,
  },
  surface: { borderRadius: 10 },
});
