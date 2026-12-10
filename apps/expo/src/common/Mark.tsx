import { StyleSheet, View } from "react-native";

// Brand mark drawn in plain Views (90-unit grid from `brand/mark.svg`) so it adapts to theme colours.
export function Mark({
  size,
  color,
  rabbitColor,
}: {
  size: number;
  color: string;
  rabbitColor: string;
}) {
  const u = size / 90;
  const ear = { width: 16 * u, height: 38 * u, top: 26 * u, backgroundColor: rabbitColor };
  const head = {
    width: 42 * u,
    height: 42 * u,
    left: 24 * u,
    top: 60 * u,
    backgroundColor: rabbitColor,
  };
  return (
    <View style={[styles.opening, { width: size, height: size, backgroundColor: color }]}>
      <View style={[styles.part, ear, { left: 28 * u, transform: [{ rotate: "-10deg" }] }]} />
      <View style={[styles.part, ear, { left: 46 * u, transform: [{ rotate: "10deg" }] }]} />
      <View style={[styles.part, head]} />
    </View>
  );
}

const styles = StyleSheet.create({
  opening: { borderRadius: "50%", overflow: "hidden" },
  part: { position: "absolute", borderRadius: "50%" },
});
