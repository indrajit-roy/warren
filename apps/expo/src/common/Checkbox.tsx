import type { ReactNode } from "react";
import { Pressable, StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { clamp01, pressDepth, pressSpring, useGrip, useShownValue, useSpring } from "./motion";
import { shared, useColors } from "./theme";

const boxFade = {
  transitionProperty: ["backgroundColor", "borderColor"] as ("backgroundColor" | "borderColor")[],
  transitionDuration: 160,
};

export function Checkbox({
  label,
  value,
  onChange,
  children,
  testID,
}: {
  label: string;
  value: boolean;
  onChange: (value: boolean) => void;
  children: ReactNode;
  testID?: string;
}) {
  const colors = useColors();
  const [shownValue, markPressed] = useShownValue(value);
  const { grip, pointerProps } = useGrip();
  const tick = useSpring(shownValue ? 1 : 0, pressSpring);
  const boxStyle = useAnimatedStyle(() => ({
    transform: [{ scale: 1 - pressDepth(grip.value) * 0.12 }],
  }));
  const tickStyle = useAnimatedStyle(() => ({
    opacity: clamp01(tick.value),
    transform: [{ rotate: "45deg" }, { scale: 0.5 + 0.5 * tick.value }],
  }));

  return (
    <Pressable
      accessibilityRole="checkbox"
      accessibilityLabel={label}
      aria-checked={value}
      testID={testID}
      style={[shared.line, shared.grow, styles.target]}
      {...pointerProps}
      onPress={() => {
        markPressed();
        onChange(!value);
      }}
    >
      <Animated.View
        style={[
          styles.box,
          {
            borderColor: shownValue ? colors.accent : colors.ink3,
            backgroundColor: shownValue ? colors.accent : "transparent",
          },
          boxFade,
          boxStyle,
        ]}
      >
        <Animated.View style={[styles.tick, { borderColor: colors.onStrong }, tickStyle]} />
      </Animated.View>
      {children}
    </Pressable>
  );
}

const styles = StyleSheet.create({
  target: { minHeight: 28 },
  box: {
    width: 16,
    height: 16,
    borderWidth: 1.5,
    borderRadius: 5,
    alignItems: "center",
    justifyContent: "center",
  },
  tick: { width: 5, height: 8.5, marginTop: -2, borderRightWidth: 1.75, borderBottomWidth: 1.75 },
});
