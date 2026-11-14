import { Pressable, StyleSheet, Text } from "react-native";
import { shared } from "./styles";
import { useColors } from "./theme";

/**
 * A button with a fill, or a quiet text button.
 *
 * @example
 * <Button label="Add profile" look="accent" onPress={open} />
 */
export function Button({
  label,
  look = "fill",
  disabled = false,
  onPress,
}: {
  label: string;
  look?: "fill" | "onInset" | "accent" | "danger" | "text" | "textAccent" | "textDanger";
  disabled?: boolean;
  onPress: () => void;
}) {
  const colors = useColors();
  const isText = look.startsWith("text");
  const background = {
    fill: colors.fill,
    onInset: colors.surface,
    accent: colors.accent,
    danger: colors.down,
    text: undefined,
    textAccent: undefined,
    textDanger: undefined,
  }[look];
  const textColor = {
    fill: colors.ink,
    onInset: colors.ink,
    accent: colors.onStrong,
    danger: colors.onStrong,
    text: colors.ink2,
    textAccent: colors.accent,
    textDanger: colors.down,
  }[look];
  return (
    <Pressable
      accessibilityRole="button"
      disabled={disabled}
      onPress={onPress}
      style={[
        !isText && styles.button,
        { backgroundColor: background, opacity: disabled ? 0.6 : 1 },
      ]}
    >
      <Text style={[isText ? shared.small : styles.label, { color: textColor }]}>{label}</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  button: { height: 28, paddingHorizontal: 12, borderRadius: 7, justifyContent: "center" },
  label: { fontSize: 13, fontWeight: "500" },
});
