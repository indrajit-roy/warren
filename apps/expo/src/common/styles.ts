import { StyleSheet } from "react-native";

/** The layout and text styles that more than one file uses. */
export const shared = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  wrap: { flexWrap: "wrap" },
  grow: { flex: 1, minWidth: 0 },
  title: { fontSize: 16, fontWeight: "600" },
  name: { fontSize: 13, fontWeight: "500" },
  body: { fontSize: 12.5 },
  small: { fontSize: 12, fontWeight: "500" },
  input: { flex: 1, minWidth: 0, height: 28, paddingHorizontal: 10, borderRadius: 7, fontSize: 13 },
  surface: { borderRadius: 10 },
});
