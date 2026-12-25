import { defineConfig } from 'vitest/config';

export default defineConfig({
  // Base content lives in ../content and is served dynamically from the site root.
  publicDir: '../content',
  server: {
    host: '127.0.0.1',
    port: 5173,
    fs: { allow: ['..'] },
  },
  build: { target: 'es2022', chunkSizeWarningLimit: 2000 },
  test: {
    environment: 'node',
    include: ['tests/**/*.test.ts'],
  },
});
