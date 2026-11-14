import { observer } from "mobx-react-lite";
import type { ThemeStore } from "./theme-store.ts";

/** Button that asks the core to switch theme. Disabled until the first theme is known. */
export const ThemeToggle = observer(function ThemeToggle({ store }: { store: ThemeStore }) {
  const isDark = store.theme === "dark";
  return (
    <button
      type="button"
      aria-pressed={isDark}
      disabled={store.theme === undefined}
      onClick={() => void store.toggle()}
    >
      {isDark ? "Switch to light mode" : "Switch to dark mode"}
    </button>
  );
});
