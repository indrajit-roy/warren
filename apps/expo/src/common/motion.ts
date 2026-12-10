import { useEffect, useState } from "react";
import { useSharedValue, withSpring } from "react-native-reanimated";

export const turnSpring = { mass: 0.6, damping: 10, stiffness: 230 };
export const pressSpring = { mass: 0.4, damping: 14, stiffness: 320 };
export const switchSpring = { mass: 0.6, damping: 14, stiffness: 230 };
export const panelSpring = { mass: 0.7, damping: 15, stiffness: 190 };
export const colorFade = {
  transitionProperty: "backgroundColor",
  transitionDuration: 220,
} as const;

export function clamp01(value: number): number {
  "worklet";
  return Math.min(Math.max(value, 0), 1);
}

export function pressDepth(grip: number): number {
  "worklet";
  return clamp01((grip - 0.35) / 0.65);
}

export function useSpring(target: number, spring: typeof turnSpring) {
  const value = useSharedValue(target);
  useEffect(() => {
    value.set(withSpring(target, spring));
  }, [target, spring, value]);
  return value;
}

// Tracks pointer state on a Pressable: 0 at rest, 0.35 hovered, 1 pressed.
export function useGrip() {
  const [isHovered, setIsHovered] = useState(false);
  const [isPressed, setIsPressed] = useState(false);
  const grip = useSpring(isPressed ? 1 : isHovered ? 0.35 : 0, pressSpring);
  const pointerProps = {
    onHoverIn: () => setIsHovered(true),
    onHoverOut: () => setIsHovered(false),
    onPressIn: () => setIsPressed(true),
    onPressOut: () => setIsPressed(false),
  };
  return { grip, pointerProps };
}

// Optimistic boolean value: shows the toggled state at once, then reverts after 2 s if unchanged.
export function useShownValue(value: boolean): [shownValue: boolean, markPressed: () => void] {
  const [pressedFrom, setPressedFrom] = useState<boolean | undefined>(undefined);
  useEffect(() => {
    if (pressedFrom === undefined) return;
    const timer = setTimeout(() => setPressedFrom(undefined), 2000);
    return () => clearTimeout(timer);
  }, [pressedFrom]);
  return [pressedFrom === value ? !value : value, () => setPressedFrom(value)];
}

// Mounts immediately when opened, and unmounts after `delayMs` when closed so springs can finish.
export function useMounted(isOpen: boolean, delayMs: number): boolean {
  const [isMounted, setIsMounted] = useState(isOpen);
  if (isOpen && !isMounted) setIsMounted(true);
  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setIsMounted(false), delayMs);
    return () => clearTimeout(timer);
  }, [isOpen, delayMs]);
  return isMounted;
}
