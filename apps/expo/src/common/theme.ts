import { useColorScheme } from "react-native";
import type { Colors } from "@warren/core/tokens";
import { darkColors, lightColors } from "@warren/core/tokens";

/** Gives the colours for the theme of the window. The Tauri core sets that theme. */
export function useColors(): Colors {
  return useColorScheme() === "dark" ? darkColors : lightColors;
}
