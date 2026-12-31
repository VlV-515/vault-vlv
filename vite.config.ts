import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1480, strictPort: true, host: '127.0.0.1', watch: { ignored: ['**/src-tauri/**', '**/dist/**'] } },
  // `dist/` holds the packaged .app, so the web bundle goes to `build/`.
  build: { outDir: 'build', target: 'safari16' },
  // The colors of the styles are tested too.
  test: { include: ['src/**/*.test.ts'], css: true },
});
