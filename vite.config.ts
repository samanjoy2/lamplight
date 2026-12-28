import { defineConfig } from "vite";

export default defineConfig({
  esbuild: { jsx: "automatic" },
  build: {
    // Pictures stay files: the app does not load any that are packed into the code.
    assetsInlineLimit: 0,
    rollupOptions: {
      // Motion marks its files for server rendering, which means nothing here.
      onwarn: (warning, warn) => warning.code !== "MODULE_LEVEL_DIRECTIVE" && warn(warning),
    },
  },
  server: { host: "127.0.0.1", port: 5180, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
});
