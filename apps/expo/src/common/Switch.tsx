import { switchSpring, useSpring } from "./motion";
import { SwitchBody } from "./SwitchBody";
import { useColors } from "./theme";
import { useShownValue } from "./useShownValue";

/**
 * A switch for a change that is done at once, for example a setting.
 *
 * @example
 * <Switch label="Use stag.example.com" value={isOn} onColor={colors.accent} onChange={setIsOn} />
 */
export function Switch({
  label,
  value,
  onColor,
  onChange,
}: {
  label: string;
  value: boolean;
  onColor: string;
  onChange: (value: boolean) => void;
}) {
  const colors = useColors();
  const [shownValue, markPressed] = useShownValue(value);
  const position = useSpring(shownValue ? 1 : 0, switchSpring);
  return (
    <SwitchBody
      label={label}
      checked={value}
      trackColor={shownValue ? onColor : colors.fillStrong}
      position={position}
      onPress={() => {
        markPressed();
        onChange(!value);
      }}
    />
  );
}
