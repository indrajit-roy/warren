import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite-plus";

// Builds the download page into dist/. The Worker in worker/ serves dist/ and the releases.
export default defineConfig({
  plugins: [svelte()],
});
