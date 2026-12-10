import type { ReactNode } from "react";
import { useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { clamp01, panelSpring, useMounted, useSpring } from "./motion";

// Animates open/closed with a spring and unmounts after closing so hidden controls cannot take focus.
export function Collapsible({ isOpen, children }: { isOpen: boolean; children: ReactNode }) {
  const isMounted = useMounted(isOpen, 500);
  const [contentHeight, setContentHeight] = useState(0);
  const height = useSpring(isOpen ? contentHeight : 0, panelSpring);
  const panelStyle = useAnimatedStyle(() => ({ height: Math.max(height.value, 0) }));
  const contentStyle = useAnimatedStyle(() => {
    const shown = contentHeight > 0 ? clamp01(height.value / contentHeight) : 0;
    return { opacity: shown, transform: [{ translateY: (shown - 1) * 8 }] };
  });

  return (
    <Animated.View style={[styles.panel, panelStyle]}>
      {isMounted && (
        <Animated.View
          style={[styles.content, contentStyle]}
          onLayout={(event) => setContentHeight(event.nativeEvent.layout.height)}
        >
          {children}
        </Animated.View>
      )}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  panel: { overflow: "hidden" },
  content: { position: "absolute", top: 0, left: 0, right: 0, paddingBottom: 6 },
});
