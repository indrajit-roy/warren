import { useColorScheme } from "react-native";
import type { Colors } from "@tinytunl/core/tokens";
import { darkColors, lightColors } from "@tinytunl/core/tokens";

/** Gives the colours for the theme of the window. The Tauri core sets that theme. */
export function useColors(): Colors {
  return useColorScheme() === "dark" ? darkColors : lightColors;
}
