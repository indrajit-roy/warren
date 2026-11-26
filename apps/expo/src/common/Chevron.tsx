import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { turnSpring, useSpring } from "./motion";
import { uiFont } from "./styles";

/** The small arrow of a row. It turns a quarter with a spring when the row opens. */
export function Chevron({ isOpen, color }: { isOpen: boolean; color: string }) {
  const turn = useSpring(isOpen ? 1 : 0, turnSpring);
  const style = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 90}deg` }] }));
  return <Animated.Text style={[styles.chevron, { color }, style]}>›</Animated.Text>;
}

const styles = StyleSheet.create({
  chevron: { ...uiFont, width: 14, textAlign: "center", fontSize: 14 },
});
