import { useEffect, useState } from "react";

/**
 * Gives the value that a switch shows. After a press, the switch shows the wanted value at
 * once and does not wait for the answer of the core. If the real value does not change in two
 * seconds, the switch shows the real value again.
 *
 * @example
 * const [shownValue, markPressed] = useShownValue(isOn);
 * // on press: markPressed(); then ask the core for the change
 */
export function useShownValue(value: boolean): [shownValue: boolean, markPressed: () => void] {
  // The value at the last press.
  const [pressedFrom, setPressedFrom] = useState<boolean | undefined>(undefined);

  useEffect(() => {
    if (pressedFrom === undefined) return;
    const timer = setTimeout(() => setPressedFrom(undefined), 2000);
    return () => clearTimeout(timer);
  }, [pressedFrom]);

  return [pressedFrom === value ? !value : value, () => setPressedFrom(value)];
}
