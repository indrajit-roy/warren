import { useColorScheme } from "react-native";
import type { Colors, Glass } from "@warren/core/tokens";
import { darkColors, darkGlass, lightColors, lightGlass } from "@warren/core/tokens";

/** Gives the colours for the theme of the window. The Tauri core sets that theme. */
export function useColors(): Colors {
  return useColorScheme() === "dark" ? darkColors : lightColors;
}

/**
 * Gives the glass surface for the theme of the window.
 *
 * @example
 * <View style={[styles.sheet, useGlass()]} />
 */
export function useGlass(): Glass {
  return useColorScheme() === "dark" ? darkGlass : lightGlass;
}
