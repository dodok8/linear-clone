import { defineConfig } from 'oxfmt';

export default defineConfig({
  singleQuote: true,
  ignorePatterns: [
    '**/__generated__/**',
    '**/*.gen.*',
    'file-routes.d.ts',
    'pnpm-lock.yaml',
    'AGENTS.md',
    'dist',
  ],
});
