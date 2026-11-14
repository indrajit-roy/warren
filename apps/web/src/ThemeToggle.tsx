import { observer } from "mobx-react-lite";
import { themeToggle } from "./App.css.ts";
import type { ThemeStore } from "@control-plane/core/theme-store";
import { visuallyHidden } from "./ui.css.ts";

/** Icon button that asks the core to switch theme. Disabled until the first theme is known. */
export const ThemeToggle = observer(function ThemeToggle({ store }: { store: ThemeStore }) {
  const isDark = store.theme === "dark";
  const label = isDark ? "Switch to light mode" : "Switch to dark mode";
  return (
    <button
      type="button"
      className={`${themeToggle} theme-toggle`}
      title={label}
      aria-pressed={isDark}
      disabled={store.theme === undefined}
      onClick={() => void store.toggle()}
    >
      {/* The icon comes from CSS, so the text of the button is only this label. */}
      <span className={visuallyHidden}>{label}</span>
    </button>
  );
});
