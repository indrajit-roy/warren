import { useState } from "react";
import { Pressable, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { colorFade, turnSpring, useSpring } from "../../common/motion";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";

/**
 * The last row of the list. A press opens and closes the "add a profile" block below it. The
 * plus sign turns to a cross while the block is open.
 *
 * @example
 * <AddRow isOpen={isAdding} onPress={() => setIsAdding(!isAdding)} />
 */
export function AddRow({ isOpen, onPress }: { isOpen: boolean; onPress: () => void }) {
  const colors = useColors();
  const [isHovered, setIsHovered] = useState(false);
  const turn = useSpring(isOpen ? 1 : 0, turnSpring);
  const plusStyle = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 45}deg` }] }));
  return (
    <Pressable
      accessibilityRole="button"
      aria-expanded={isOpen}
      testID="vpn-add"
      onHoverIn={() => setIsHovered(true)}
      onHoverOut={() => setIsHovered(false)}
      onPress={onPress}
    >
      <Animated.View
        style={[
          styles.addRow,
          { backgroundColor: isHovered ? colors.hover : "transparent" },
          colorFade,
        ]}
      >
        <Animated.View style={[styles.plus, plusStyle]}>
          <View style={[styles.plusBar, { backgroundColor: colors.accent }]} />
          <View style={[styles.plusBar, styles.plusUpright, { backgroundColor: colors.accent }]} />
        </Animated.View>
        <Text style={[shared.action, styles.addLabel, { color: colors.accent }]}>Add profile</Text>
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  addRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
    height: 42,
    paddingHorizontal: 12,
    borderRadius: 12,
  },
  plus: { width: 12, height: 12, alignItems: "center", justifyContent: "center" },
  plusBar: { position: "absolute", width: 11, height: 1.6, borderRadius: 1 },
  plusUpright: { transform: [{ rotate: "90deg" }] },
  addLabel: { fontSize: 14 },
});
