import { StyleSheet, View } from "react-native";

/**
 * The mark of the brand: a round opening with a rabbit that looks in. It is drawn with plain
 * views in the measures of `brand/mark.svg` (a 90 unit square), so it takes the colours of the
 * theme and needs no image file.
 *
 * @example
 * <Mark size={24} color={colors.title} rabbitColor={colors.bg} />
 */
export function Mark({
  size,
  color,
  rabbitColor,
}: {
  size: number;
  color: string;
  /** The colour of the rabbit. Give the colour that is behind the mark. */
  rabbitColor: string;
}) {
  const unit = size / 90;
  const ear = { width: 16 * unit, height: 38 * unit, top: 26 * unit, backgroundColor: rabbitColor };
  return (
    <View style={[styles.opening, { width: size, height: size, backgroundColor: color }]}>
      <View style={[styles.part, ear, { left: 28 * unit, transform: [{ rotate: "-10deg" }] }]} />
      <View style={[styles.part, ear, { left: 46 * unit, transform: [{ rotate: "10deg" }] }]} />
      <View
        style={[
          styles.part,
          {
            width: 42 * unit,
            height: 42 * unit,
            left: 24 * unit,
            top: 60 * unit,
            backgroundColor: rabbitColor,
          },
        ]}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  // The opening cuts off the part of the head that is below it.
  opening: { borderRadius: "50%", overflow: "hidden" },
  part: { position: "absolute", borderRadius: "50%" },
});
