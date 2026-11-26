import { useEffect } from "react";
import { StyleSheet } from "react-native";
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
import { switchSpring } from "./motion";
import { SwitchBody } from "./SwitchBody";
import { useColors } from "./theme";
import { useShownValue } from "./useShownValue";

/** What the switch waits for: nothing, the end of a change, or it shows a failed change. */
export type SwitchPhase = "idle" | "busy" | "failed";

/**
 * A switch for a change that takes time and can fail, for example a VPN connection.
 * - `phase="busy"`: the knob moves to and fro and the track is amber, until the change ends.
 * - `phase="failed"`: the knob goes back, the switch shakes one time and the track is red for
 *   a moment.
 *
 * @example
 * <AsyncSwitch label="Staging VPN" value={isOn} phase="busy" onColor={colors.upTrack} onChange={toggle} />
 */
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
  /** A stable name for the end-to-end checks. React Native Web gives it as `data-testid`. */
  testID?: string;
}) {
  const colors = useColors();
  const [shownValue, markPressed] = useShownValue(value);
  const position = useSharedValue(shownValue ? 1 : 0);
  const failGlow = useSharedValue(0);
  const shake = useSharedValue(0);

  // Busy: go to the far side and back, again and again. Not busy: settle on the side of the
  // value, from the place where the knob is at that moment.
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

  const failStyle = useAnimatedStyle(() => ({ opacity: failGlow.value }));

  return (
    <SwitchBody
      label={label}
      checked={value}
      isBusy={phase === "busy"}
      trackColor={phase === "busy" ? colors.warnTrack : shownValue ? onColor : colors.fillStrong}
      position={position}
      shake={shake}
      testID={testID}
      onPress={() => {
        markPressed();
        onChange(!value);
      }}
    >
      {/* The red of a failed change lies over the track and fades out. */}
      <Animated.View
        style={[
          StyleSheet.absoluteFill,
          styles.failLayer,
          { backgroundColor: colors.down },
          failStyle,
        ]}
      />
    </SwitchBody>
  );
}

const styles = StyleSheet.create({ failLayer: { borderRadius: 12 } });
