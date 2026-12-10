import type { ReactNode } from "react";
import { Pressable, StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { pressDepth, useGrip } from "./motion";
import { shared, uiFont, useColors } from "./theme";

type Look = "fill" | "accent" | "danger" | "text" | "textAccent" | "textDanger";

export function Button({
  label,
  icon,
  look = "fill",
  disabled = false,
  expanded,
  onPress,
  testID,
}: {
  label: string;
  icon?: (color: string) => ReactNode;
  look?: Look;
  disabled?: boolean;
  expanded?: boolean;
  onPress: () => void;
  testID?: string;
}) {
  const colors = useColors();
  const { grip, pointerProps } = useGrip();
  const isText = look.startsWith("text");
  const [background, textColor]: [string | undefined, string] = {
    fill: [colors.fill, colors.ink],
    accent: [colors.accent, colors.onStrong],
    danger: [colors.down, colors.onStrong],
    text: [undefined, colors.ink2],
    textAccent: [undefined, colors.accent],
    textDanger: [undefined, colors.down],
  }[look] as [string | undefined, string];
  const pressStyle = useAnimatedStyle(() => ({
    transform: [{ scale: 1 - pressDepth(grip.value) * 0.04 }],
  }));
  const layerStyle = useAnimatedStyle(() => ({
    opacity: Math.max(grip.value, expanded ? 0.35 : 0) * 0.14,
  }));
  const shape = isText ? styles.textButton : styles.button;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={icon ? label : undefined}
      aria-expanded={expanded}
      testID={testID}
      disabled={disabled}
      onPress={onPress}
      {...pointerProps}
    >
      <Animated.View
        style={[
          shape,
          icon !== undefined && styles.iconButton,
          { backgroundColor: background, opacity: disabled ? 0.6 : 1 },
          pressStyle,
        ]}
      >
        {!disabled && (
          <Animated.View
            style={[
              StyleSheet.absoluteFill,
              shape,
              styles.layer,
              { backgroundColor: textColor },
              layerStyle,
            ]}
          />
        )}
        {icon ? (
          icon(textColor)
        ) : (
          <Text style={[isText ? shared.action : styles.label, { color: textColor }]}>{label}</Text>
        )}
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  button: { height: 30, paddingHorizontal: 13, borderRadius: 8, justifyContent: "center" },
  // Negative horizontal margin keeps quiet text button labels aligned with surrounding text.
  textButton: {
    height: 24,
    paddingHorizontal: 6,
    marginHorizontal: -6,
    borderRadius: 6,
    justifyContent: "center",
  },
  iconButton: { alignItems: "center" },
  layer: { height: "auto", paddingHorizontal: 0, marginHorizontal: 0 },
  label: { ...uiFont, fontSize: 14, fontWeight: "600" },
});
