import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { makeAutoObservable, runInAction } from "mobx";
import { z } from "zod";

const themeSchema = z.enum(["light", "dark", "system"]);
/** The theme setting. With "system", the app has the theme of the system. */
export type Theme = z.infer<typeof themeSchema>;

/**
 * Keeps the theme setting in step with the Rust core.
 * The core owns the setting; this store only mirrors it for the theme control.
 *
 * @example
 * const store = new ThemeStore();
 * store.start();
 * store.select("system"); // the core follows the system and emits "theme-changed"
 */
export class ThemeStore {
  theme: Theme | undefined = undefined;
  error: string | undefined = undefined;

  constructor() {
    makeAutoObservable(this);
  }

  /** Reads the setting from the core and listens for later changes (tray or window). */
  async start(): Promise<void> {
    // Subscribe first so a change during the get_theme call is not lost.
    await listen<unknown>("theme-changed", (event) => {
      const parsed = themeSchema.safeParse(event.payload);
      if (parsed.success) this.setTheme(parsed.data);
    });
    await this.run(() => invoke<unknown>("get_theme"));
  }

  /** Asks the core to use this theme setting. */
  async select(theme: Theme): Promise<void> {
    await this.run(() => invoke<unknown>("set_theme", { theme }));
  }

  /** Stores a validated theme setting. */
  setTheme(theme: Theme): void {
    this.theme = theme;
    this.error = undefined;
  }

  /** Calls a core command that returns the setting, then validates and stores the result or the error. */
  private async run(command: () => Promise<unknown>): Promise<void> {
    try {
      const theme = themeSchema.parse(await command());
      this.setTheme(theme);
    } catch (error) {
      runInAction(() => {
        this.error = error instanceof Error ? error.message : String(error);
      });
    }
  }
}

/** The one theme store for the app. `main.tsx` calls `start()` once. */
export const themeStore = new ThemeStore();
