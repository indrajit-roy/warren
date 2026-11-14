import { vanillaExtractPlugin } from "@vanilla-extract/vite-plugin";
import react from "@vitejs/plugin-react";
import { defineConfig, lazyPlugins } from "vite-plus";

// The format and lint rules for the whole repository are in the vite.config.ts of the root.
export default defineConfig({
  plugins: lazyPlugins(() => [react(), vanillaExtractPlugin()]),
});
