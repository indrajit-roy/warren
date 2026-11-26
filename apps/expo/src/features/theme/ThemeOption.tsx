import { useState } from "react";
import { Pressable, StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { colorFade } from "../../common/motion";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";

/**
 * One line of the theme menu. The line of the current setting has a check mark.
 *
 * @example
 * <ThemeOption label="System" isSelected testID="theme-option:system" onPress={choose} />
 */
export function ThemeOption({
  label,
  isSelected,
  testID,
  onPress,
}: {
  label: string;
  isSelected: boolean;
  testID: string;
  onPress: () => void;
}) {
  const colors = useColors();
  const [isHovered, setIsHovered] = useState(false);
  return (
    <Pressable
      role="radio"
      aria-checked={isSelected}
      testID={testID}
      onHoverIn={() => setIsHovered(true)}
      onHoverOut={() => setIsHovered(false)}
      onPress={onPress}
    >
      <Animated.View
        style={[
          styles.option,
          { backgroundColor: isHovered ? colors.hover : "transparent" },
          colorFade,
        ]}
      >
        <Text style={[shared.body, shared.grow, { color: colors.ink }]}>{label}</Text>
        {isSelected && <View style={[styles.tick, { borderColor: colors.accent }]} />}
      </Animated.View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  option: {
    flexDirection: "row",
    alignItems: "center",
    height: 30,
    paddingLeft: 9,
    paddingRight: 12,
    borderRadius: 7,
  },
  // Two sides of a small box, turned 45 degrees, make the check mark.
  tick: {
    width: 5,
    height: 9,
    marginTop: -3,
    borderRightWidth: 1.7,
    borderBottomWidth: 1.7,
    transform: [{ rotate: "45deg" }],
  },
});
