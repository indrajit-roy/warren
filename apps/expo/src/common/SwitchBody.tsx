import type { ReactNode } from "react";
import { Pressable, StyleSheet } from "react-native";
import type { SharedValue } from "react-native-reanimated";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { clamp01, colorFade, useGrip } from "./motion";

const trackWidth = 42;
const trackPadding = 3;
const knobSize = 18;
const knobRoom = trackWidth - trackPadding * 2;

/**
 * The part that `Switch` and `AsyncSwitch` share: the flat track, the knob, and the response
 * to the pointer. Pointer over it: the knob grows a little. Press: the knob becomes a short
 * pill. The caller owns `position` (0 is off, 1 is on), so it decides how the knob moves.
 *
 * @example
 * <SwitchBody label="Staging VPN" checked={isOn} trackColor="#128a52" position={position} onPress={toggle} />
 */
export function SwitchBody({
  label,
  checked,
  isBusy = false,
  trackColor,
  position,
  shake,
  onPress,
  children,
  testID,
}: {
  label: string;
  checked: boolean;
  isBusy?: boolean;
  trackColor: string;
  position: SharedValue<number>;
  /** A sideways offset of the whole track in pixels, for a "no" shake. */
  shake?: SharedValue<number>;
  onPress: () => void;
  /** A layer between the track and the knob, for example the red of a failed change. */
  children?: ReactNode;
  /** A stable name for the end-to-end checks. React Native Web gives it as `data-testid`. */
  testID?: string;
}) {
  const { grip, pointerProps } = useGrip();

  const knobStyle = useAnimatedStyle(() => {
    const travelled = clamp01(position.value);
    // The knob is a little longer at the middle of its travel.
    const width = knobSize + grip.value * 6 + Math.sin(Math.PI * travelled) * 4;
    return { width, transform: [{ translateX: travelled * (knobRoom - width) }] };
  });
  const shakeStyle = useAnimatedStyle(() => ({ transform: [{ translateX: shake?.value ?? 0 }] }));

  return (
    <Pressable
      accessibilityRole="switch"
      accessibilityLabel={label}
      aria-checked={checked}
      aria-busy={isBusy}
      testID={testID}
      hitSlop={6}
      {...pointerProps}
      onPress={onPress}
    >
      <Animated.View style={[styles.track, { backgroundColor: trackColor }, colorFade, shakeStyle]}>
        {children}
        <Animated.View style={[styles.knob, knobStyle]} />
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  track: {
    width: trackWidth,
    height: knobSize + trackPadding * 2,
    padding: trackPadding,
    borderRadius: 12,
  },
  knob: {
    width: knobSize,
    height: knobSize,
    borderRadius: knobSize / 2,
    backgroundColor: "#ffffff",
    boxShadow: "0 1px 2px rgba(0, 0, 0, 0.25)",
  },
});
