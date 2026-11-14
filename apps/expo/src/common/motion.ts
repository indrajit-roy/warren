import { useEffect } from "react";
import { useSharedValue, withSpring } from "react-native-reanimated";

// A light part on a soft spring goes a little past its end point and comes back.
export const turnSpring = { mass: 0.6, damping: 10, stiffness: 230 };
export const pressSpring = { mass: 0.4, damping: 14, stiffness: 320 };
// The knob of a switch goes only a little past its end point.
export const switchSpring = { mass: 0.6, damping: 14, stiffness: 230 };
export const panelSpring = { mass: 0.7, damping: 15, stiffness: 190 };
export const colorFade = {
  transitionProperty: "backgroundColor",
  transitionDuration: 220,
} as const;

type Spring = typeof turnSpring;

/** Limits a number to the range 0 to 1. A spring goes past its end points, a fade must not. */
export function clamp01(value: number): number {
  "worklet";
  return Math.min(Math.max(value, 0), 1);
}

/**
 * Gives an animated value that follows `target` with a spring.
 *
 * @example
 * const turn = useSpring(isOpen ? 1 : 0, panelSpring); // moves from 0 to 1 when isOpen changes
 */
export function useSpring(target: number, spring: Spring) {
  const value = useSharedValue(target);
  useEffect(() => {
    value.set(withSpring(target, spring));
  }, [target, spring, value]);
  return value;
}
