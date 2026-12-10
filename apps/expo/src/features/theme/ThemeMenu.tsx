import { observer } from "mobx-react-lite";
import type { ComponentRef } from "react";
import { useEffect, useRef, useState } from "react";
import { Platform, Pressable, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { themeStore, type Theme } from "@warren/core/theme-store";
import { Button } from "../../common/Button";
import { clamp01, colorFade, switchSpring, useMounted, useSpring } from "../../common/motion";
import { shared, useColors } from "../../common/theme";

const options: [Theme, string][] = [
  ["system", "System"],
  ["light", "Light"],
  ["dark", "Dark"],
];

export const ThemeMenu = observer(function ThemeMenu() {
  const colors = useColors();
  const [isOpen, setIsOpen] = useState(false);
  const [hovered, setHovered] = useState<Theme | undefined>(undefined);
  const isMounted = useMounted(isOpen, 300);
  const root = useRef<ComponentRef<typeof View>>(null);
  const shown = useSpring(isOpen ? 1 : 0, switchSpring);

  // shortcut: web-only outside-click and Escape close; add a backdrop when making a native build.
  useEffect(() => {
    if (!isOpen || Platform.OS !== "web") return;
    const onPointerDown = (event: PointerEvent) => {
      const el: unknown = root.current;
      if (!(el instanceof Node && event.target instanceof Node && el.contains(event.target))) {
        setIsOpen(false);
      }
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setIsOpen(false);
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [isOpen]);

  const menuStyle = useAnimatedStyle(() => ({
    opacity: clamp01(shown.value),
    transform: [{ scale: 0.96 + 0.04 * shown.value }, { translateY: (shown.value - 1) * 4 }],
  }));

  return (
    <View ref={root}>
      {/* Drawn half-filled ring: the "◐" glyph fell back to a clipped font on Linux. */}
      <Button
        label="Theme"
        icon={(color) => (
          <View style={[styles.ring, { borderColor: color }]}>
            <View style={[styles.half, { backgroundColor: color }]} />
          </View>
        )}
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
          {options.map(([theme, label]) => {
            const isSelected = themeStore.theme === theme;
            return (
              <Pressable
                key={theme}
                role="radio"
                aria-checked={isSelected}
                testID={`theme-option:${theme}`}
                onHoverIn={() => setHovered(theme)}
                onHoverOut={() => setHovered((cur) => (cur === theme ? undefined : cur))}
                onPress={() => {
                  setIsOpen(false);
                  void themeStore.select(theme);
                }}
              >
                <Animated.View
                  style={[
                    styles.option,
                    { backgroundColor: hovered === theme ? colors.hover : "transparent" },
                    colorFade,
                  ]}
                >
                  <Text style={[shared.body, shared.grow, { color: colors.ink }]}>{label}</Text>
                  {isSelected && <View style={[styles.tick, { borderColor: colors.accent }]} />}
                </Animated.View>
              </Pressable>
            );
          })}
        </Animated.View>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  ring: { width: 13, height: 13, borderRadius: 6.5, borderWidth: 1.5, overflow: "hidden" },
  half: { position: "absolute", top: 0, bottom: 0, left: 0, width: "50%" },
  menu: {
    position: "absolute",
    top: 32,
    right: 0,
    width: 148,
    padding: 5,
    borderRadius: 12,
    transformOrigin: "top right",
  },
  option: {
    flexDirection: "row",
    alignItems: "center",
    height: 30,
    paddingLeft: 9,
    paddingRight: 12,
    borderRadius: 7,
  },
  tick: {
    width: 5,
    height: 9,
    marginTop: -3,
    borderRightWidth: 1.7,
    borderBottomWidth: 1.7,
    transform: [{ rotate: "45deg" }],
  },
});
