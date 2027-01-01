import { fileRoutes } from 'filesystem-routing/vite';
import { defineConfig } from 'vitest/config';
import solid from '@solidjs/vite-plugin';
import relay from 'vite-plugin-relay-lite';
import { cjsInterop } from 'vite-plugin-cjs-interop';

export default defineConfig({
  // Turnkey client mode: no index.html and no mount file — the plugin generates
  // the entries around src/App.tsx (wrapped in src/Document.tsx) and `vite build`
  // prerenders the shell into a purely static dist/client.
  plugins: [
    // `extensions` makes @solidjs/vite-plugin also compile the `?pick=` route
    // modules the fileRoutes plugin emits (their ids end in a query string).
    solid({
      start: { nodeServer: true },
      ssr: true,
      extensions: ['.jsx', '.tsx'],
      diagnostics: true,
    }),
    fileRoutes({ types: true }),
    relay(),
    cjsInterop({ dependencies: ['relay-runtime'] }),
  ],
  server: {
    port: 3000,
    proxy: {
      '/graphql': 'http://127.0.0.1:5000',
    },
  },
  test: {
    environment: 'jsdom',
    globals: false,
    setupFiles: ['./vitest-setup.ts'],
    // if you have few tests, try commenting this
    // out to improve performance:
    isolate: false,
  },
  build: {
    target: 'esnext',
    assetsInlineLimit: 0,
  },
});
