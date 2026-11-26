import { observer } from "mobx-react-lite";
import type { ComponentRef } from "react";
import { useEffect, useRef, useState } from "react";
import { Platform, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import type { Theme } from "@warren/core/theme-store";
import { themeStore } from "@warren/core/theme-store";
import { Button } from "../../common/Button";
import { ThemeIcon } from "../../common/ThemeIcon";
import { clamp01, switchSpring, useSpring } from "../../common/motion";
import { useColors } from "../../common/theme";
import { ThemeOption } from "./ThemeOption";

const options: { theme: Theme; label: string }[] = [
  { theme: "system", label: "System" },
  { theme: "light", label: "Light" },
  { theme: "dark", label: "Dark" },
];

/**
 * The theme control of the top bar: an icon button that opens a small menu with the three
 * settings (system, light, dark). A choice, a click outside the menu or the Escape key closes it.
 *
 * @example
 * <ThemeMenu />
 */
export const ThemeMenu = observer(function ThemeMenu() {
  const colors = useColors();
  const [isOpen, setIsOpen] = useState(false);
  const [isMounted, setIsMounted] = useState(false);
  const root = useRef<ComponentRef<typeof View>>(null);
  const shown = useSpring(isOpen ? 1 : 0, switchSpring);

  // Mount at once on open. On close, wait for the fade, then remove the menu.
  if (isOpen && !isMounted) setIsMounted(true);
  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setIsMounted(false), 300);
    return () => clearTimeout(timer);
  }, [isOpen]);

  // shortcut: only the web view closes the menu on an outside click or Escape. Add a backdrop
  // when a native build of this page is made.
  useEffect(() => {
    if (!isOpen || Platform.OS !== "web") return;
    const closeOnOutsidePress = (event: PointerEvent) => {
      // On the web, the ref of a View is its DOM element.
      const element: unknown = root.current;
      const isInside =
        element instanceof Node && event.target instanceof Node && element.contains(event.target);
      if (!isInside) setIsOpen(false);
    };
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setIsOpen(false);
    };
    document.addEventListener("pointerdown", closeOnOutsidePress);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePress);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [isOpen]);

  // The menu grows out of the button: it starts a little smaller, at the corner below the button.
  const menuStyle = useAnimatedStyle(() => ({
    opacity: clamp01(shown.value),
    transform: [{ scale: 0.96 + 0.04 * shown.value }, { translateY: (shown.value - 1) * 4 }],
  }));

  return (
    <View ref={root}>
      <Button
        label="Theme"
        icon={(color) => <ThemeIcon color={color} />}
        look="text"
        testID="theme-menu"
        expanded={isOpen}
        disabled={themeStore.theme === undefined}
        onPress={() => setIsOpen(!isOpen)}
      />
      {isMounted && (
        <Animated.View
          role="radiogroup"
          aria-label="Theme"
          pointerEvents={isOpen ? "auto" : "none"}
          style={[
            styles.menu,
            { backgroundColor: colors.menu, boxShadow: colors.menuShadow },
            menuStyle,
          ]}
        >
          {options.map(({ theme, label }) => (
            <ThemeOption
              key={theme}
              label={label}
              isSelected={themeStore.theme === theme}
              testID={`theme-option:${theme}`}
              onPress={() => {
                setIsOpen(false);
                void themeStore.select(theme);
              }}
            />
          ))}
        </Animated.View>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  menu: {
    position: "absolute",
    top: 32,
    // In line with the right edge of the list below.
    right: 0,
    width: 148,
    padding: 5,
    borderRadius: 12,
    transformOrigin: "top right",
  },
});
