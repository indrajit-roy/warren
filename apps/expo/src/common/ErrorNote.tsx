import { StyleSheet, Text } from "react-native";
import { uiFont } from "./styles";
import { useColors } from "./theme";

/**
 * A red note for an error that the user must see.
 *
 * @example
 * <ErrorNote text="The helper did not answer" />
 */
export function ErrorNote({ text }: { text: string }) {
  const colors = useColors();
  return (
    <Text
      accessibilityRole="alert"
      style={[styles.note, { color: colors.down, backgroundColor: colors.downBg }]}
    >
      {text}
    </Text>
  );
}

const styles = StyleSheet.create({
  note: {
    ...uiFont,
    marginBottom: 12,
    paddingVertical: 7,
    paddingHorizontal: 12,
    borderRadius: 8,
    fontSize: 12.5,
  },
});
