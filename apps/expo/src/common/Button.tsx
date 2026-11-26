import type { ReactNode } from "react";
import { Pressable, StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { pressDepth, useGrip } from "./motion";
import { shared, uiFont } from "./styles";
import { useColors } from "./theme";

/**
 * A button with a fill, or a quiet text button. With the pointer over it, a soft layer in the
 * colour of the label shows. During a press the layer is stronger and the button is a little
 * smaller.
 *
 * @example
 * <Button label="Add profile" look="accent" onPress={open} />
 * <Button label="Switch to light mode" look="text" icon={(color) => <ThemeIcon color={color} />} onPress={toggle} />
 *
 * With `icon`, the button shows the icon in the colour of the label, and `label` is only the name
 * that screen readers say.
 */
export function Button({
  label,
  icon,
  look = "fill",
  disabled = false,
  onPress,
  testID,
}: {
  label: string;
  icon?: (color: string) => ReactNode;
  look?: "fill" | "accent" | "danger" | "text" | "textAccent" | "textDanger";
  disabled?: boolean;
  onPress: () => void;
  /** A stable name for the end-to-end checks. React Native Web gives it as `data-testid`. */
  testID?: string;
}) {
  const colors = useColors();
  const { grip, pointerProps } = useGrip();
  const isText = look.startsWith("text");
  const background = {
    fill: colors.fill,
    accent: colors.accent,
    danger: colors.down,
    text: undefined,
    textAccent: undefined,
    textDanger: undefined,
  }[look];
  const textColor = {
    fill: colors.ink,
    accent: colors.onStrong,
    danger: colors.onStrong,
    text: colors.ink2,
    textAccent: colors.accent,
    textDanger: colors.down,
  }[look];
  const pressStyle = useAnimatedStyle(() => ({
    transform: [{ scale: 1 - pressDepth(grip.value) * 0.04 }],
  }));
  const layerStyle = useAnimatedStyle(() => ({ opacity: grip.value * 0.14 }));
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={icon ? label : undefined}
      testID={testID}
      disabled={disabled}
      onPress={onPress}
      {...pointerProps}
    >
      <Animated.View
        style={[
          isText ? styles.textButton : styles.button,
          icon !== undefined && styles.iconButton,
          { backgroundColor: background, opacity: disabled ? 0.6 : 1 },
          pressStyle,
        ]}
      >
        {!disabled && (
          <Animated.View
            style={[
              StyleSheet.absoluteFill,
              isText ? styles.textButton : styles.button,
              styles.layer,
              { backgroundColor: textColor },
              layerStyle,
            ]}
          />
        )}
        {icon ? (
          icon(textColor)
        ) : (
          <Text style={[isText ? shared.small : styles.label, { color: textColor }]}>{label}</Text>
        )}
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  button: { height: 28, paddingHorizontal: 12, borderRadius: 7, justifyContent: "center" },
  // The negative margin keeps the label of a text button in line with the text around it.
  textButton: {
    height: 24,
    paddingHorizontal: 6,
    marginHorizontal: -6,
    borderRadius: 6,
    justifyContent: "center",
  },
  iconButton: { alignItems: "center" },
  layer: { height: "auto", paddingHorizontal: 0, marginHorizontal: 0 },
  label: { ...uiFont, fontSize: 13, fontWeight: "500" },
});
