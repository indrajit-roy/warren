import type { ReactNode } from "react";
import { useEffect, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { clamp01, panelSpring, useSpring } from "./motion";

/**
 * Opens and closes its content with a spring. The content fades and slides in as the space
 * grows. It is removed after it closes, so a hidden button cannot get the keyboard focus.
 *
 * @example
 * <Collapsible isOpen={isOpen}><Text>Details</Text></Collapsible>
 */
export function Collapsible({ isOpen, children }: { isOpen: boolean; children: ReactNode }) {
  const [isMounted, setIsMounted] = useState(isOpen);
  const [contentHeight, setContentHeight] = useState(0);
  const height = useSpring(isOpen ? contentHeight : 0, panelSpring);

  // Mount at once on open. On close, wait for the spring to rest, then remove the content.
  if (isOpen && !isMounted) setIsMounted(true);
  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setIsMounted(false), 500);
    return () => clearTimeout(timer);
  }, [isOpen]);

  const panelStyle = useAnimatedStyle(() => ({ height: Math.max(height.value, 0) }));
  const contentStyle = useAnimatedStyle(() => {
    const shown = contentHeight > 0 ? clamp01(height.value / contentHeight) : 0;
    return { opacity: shown, transform: [{ translateY: (shown - 1) * 8 }] };
  });

  return (
    <Animated.View style={[styles.panel, panelStyle]}>
      {isMounted && (
        // The content has its natural height, so this view can measure it.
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
