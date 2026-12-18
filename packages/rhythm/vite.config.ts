import { resolve } from 'node:path'
import solid from '@solidjs/vite-plugin'
import { defineConfig } from 'vite'
import dts from 'vite-plugin-dts'

export default defineConfig({
  plugins: [
    solid(),
    dts({
      tsconfigPath: './tsconfig.build.json',
      include: ['src/**/*.ts', 'src/**/*.tsx'],
      exclude: ['src/**/*.test.ts', 'src/**/*.test.tsx'],
      rollupTypes: false,
    }),
  ],
  build: {
    target: 'es2022',
    lib: {
      entry: {
        index: resolve(import.meta.dirname, 'src/index.ts'),
        'solid-entry': resolve(import.meta.dirname, 'src/solid-entry.ts'),
      },
      formats: ['es'],
    },
    rollupOptions: {
      external: [
        /^@chronista-club\//,
        'solid-js',
        '@solidjs/web',
        '@solidjs/signals',
        /^solid-js\/.+/,
        /^@solidjs\/.+/,
      ],
      output: {
        preserveModules: false,
        entryFileNames: '[name].js',
      },
    },
    sourcemap: false,
    emptyOutDir: true,
  },
})
