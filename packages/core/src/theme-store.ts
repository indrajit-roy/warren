import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { makeAutoObservable, runInAction } from "mobx";
import { z } from "zod";

const themeSchema = z.enum(["light", "dark", "system"]);
export type Theme = z.infer<typeof themeSchema>;

// Mirrors the Rust core's theme setting; the core owns persistence and system tracking.
export class ThemeStore {
  theme: Theme | undefined = undefined;
  error: string | undefined = undefined;

  constructor() {
    makeAutoObservable(this);
  }

  async start(): Promise<void> {
    // Subscribe first so a change during get_theme is not lost.
    await listen<unknown>("theme-changed", (event) => {
      const parsed = themeSchema.safeParse(event.payload);
      if (parsed.success) this.setTheme(parsed.data);
    });
    await this.run(() => invoke<unknown>("get_theme"));
  }

  select(theme: Theme): Promise<void> {
    return this.run(() => invoke<unknown>("set_theme", { theme }));
  }

  setTheme(theme: Theme): void {
    this.theme = theme;
    this.error = undefined;
  }

  private async run(command: () => Promise<unknown>): Promise<void> {
    try {
      this.setTheme(themeSchema.parse(await command()));
    } catch (error) {
      runInAction(() => {
        this.error = error instanceof Error ? error.message : String(error);
      });
    }
  }
}

export const themeStore = new ThemeStore();
