import type { ComponentRef } from "react";
import { useEffect, useRef } from "react";
import { Platform, StyleSheet, View } from "react-native";

// On macOS the page fills the window up to its top edge, and the three window buttons lie over
// the page (`window.rs`). Linux keeps the title bar of the system.
const pageIsBelowWindowButtons = Platform.OS === "web" && navigator.userAgent.includes("Macintosh");

/**
 * The empty strip at the top of the macOS window. It keeps the page clear of the three window
 * buttons, and a drag on it moves the window, as the title bar of the system did. On other
 * systems it shows nothing.
 *
 * @example
 * <TitleStrip />
 */
export function TitleStrip() {
  const strip = useRef<ComponentRef<typeof View>>(null);
  useEffect(() => {
    // On the web, the ref of a View is its DOM element. Tauri moves the window on a drag of an
    // element that has this attribute.
    const element: unknown = strip.current;
    if (element instanceof HTMLElement) element.setAttribute("data-tauri-drag-region", "");
  }, []);
  return pageIsBelowWindowButtons ? <View ref={strip} style={styles.strip} /> : null;
}

const styles = StyleSheet.create({ strip: { height: 28 } });
