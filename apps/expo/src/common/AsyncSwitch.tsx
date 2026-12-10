import { useEffect } from "react";
import { Pressable, StyleSheet } from "react-native";
import Animated, {
  Easing,
  useAnimatedStyle,
  useSharedValue,
  withDelay,
  withRepeat,
  withSequence,
  withSpring,
  withTiming,
} from "react-native-reanimated";
import { clamp01, colorFade, switchSpring, useGrip, useShownValue } from "./motion";
import { useColors } from "./theme";

export type SwitchPhase = "idle" | "busy" | "failed";

const knobRoom = 36; // 42px track minus 3px padding on each side

// Flat switch for async changes: swings on an amber track while busy, flashes red and shakes on failure.
export function AsyncSwitch({
  label,
  value,
  phase,
  onColor,
  onChange,
  testID,
}: {
  label: string;
  value: boolean;
  phase: SwitchPhase;
  onColor: string;
  onChange: (value: boolean) => void;
  testID?: string;
}) {
  const colors = useColors();
  const [shownValue, markPressed] = useShownValue(value);
  const { grip, pointerProps } = useGrip();
  const position = useSharedValue(shownValue ? 1 : 0);
  const failGlow = useSharedValue(0);
  const shake = useSharedValue(0);

  useEffect(() => {
    if (phase !== "busy") {
      position.set(withSpring(shownValue ? 1 : 0, switchSpring));
      return;
    }
    const farSide = position.get() < 0.5 ? 1 : 0;
    position.set(
      withRepeat(
        withTiming(farSide, { duration: 620, easing: Easing.inOut(Easing.quad) }),
        -1,
        true,
      ),
    );
  }, [phase, shownValue, position]);

  useEffect(() => {
    if (phase !== "failed") return;
    failGlow.set(
      withSequence(
        withTiming(1, { duration: 120 }),
        withDelay(1000, withTiming(0, { duration: 400 })),
      ),
    );
    const step = { duration: 80 };
    shake.set(
      withDelay(
        260,
        withSequence(
          withTiming(-4, step),
          withTiming(3, step),
          withTiming(-2, step),
          withTiming(0, step),
        ),
      ),
    );
  }, [phase, failGlow, shake]);

  const knobStyle = useAnimatedStyle(() => {
    const travelled = clamp01(position.value);
    const width = 18 + grip.value * 6 + Math.sin(Math.PI * travelled) * 4;
    return { width, transform: [{ translateX: travelled * (knobRoom - width) }] };
  });
  const shakeStyle = useAnimatedStyle(() => ({ transform: [{ translateX: shake.value }] }));
  const failStyle = useAnimatedStyle(() => ({ opacity: failGlow.value }));
  const trackColor = phase === "busy" ? colors.warnTrack : shownValue ? onColor : colors.fillStrong;

  return (
    <Pressable
      accessibilityRole="switch"
      accessibilityLabel={label}
      aria-checked={value}
      aria-busy={phase === "busy"}
      testID={testID}
      hitSlop={6}
      {...pointerProps}
      onPress={() => {
        markPressed();
        onChange(!value);
      }}
    >
      <Animated.View style={[styles.track, { backgroundColor: trackColor }, colorFade, shakeStyle]}>
        <Animated.View
          style={[
            StyleSheet.absoluteFill,
            styles.failLayer,
            { backgroundColor: colors.down },
            failStyle,
          ]}
        />
        <Animated.View style={[styles.knob, knobStyle]} />
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  track: { width: 42, height: 24, padding: 3, borderRadius: 12 },
  failLayer: { borderRadius: 12 },
  knob: {
    width: 18,
    height: 18,
    borderRadius: 9,
    backgroundColor: "#ffffff",
    boxShadow: "0 1px 2px rgba(0, 0, 0, 0.25)",
  },
});
