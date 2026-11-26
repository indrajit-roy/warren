import { StyleSheet, View } from "react-native";

/**
 * The icon of the theme button: a ring with its left half filled. It is drawn, not a text
 * character, so each system shows it the same. The character "◐" came from a fallback font on
 * Linux, and the button cut it in half.
 *
 * @example
 * <ThemeIcon color={colors.ink2} />
 */
export function ThemeIcon({ color }: { color: string }) {
  return (
    <View style={[styles.ring, { borderColor: color }]}>
      <View style={[styles.half, { backgroundColor: color }]} />
    </View>
  );
}

const styles = StyleSheet.create({
  ring: { width: 13, height: 13, borderRadius: 6.5, borderWidth: 1.5, overflow: "hidden" },
  half: { position: "absolute", top: 0, bottom: 0, left: 0, width: "50%" },
});
