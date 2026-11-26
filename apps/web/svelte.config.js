import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

// TypeScript in .svelte files goes through Vite.
export default {
  preprocess: vitePreprocess(),
};
