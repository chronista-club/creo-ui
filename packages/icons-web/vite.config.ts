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
        'registry/system': resolve(import.meta.dirname, 'src/registry/system.ts'),
        'registry/status': resolve(import.meta.dirname, 'src/registry/status.ts'),
        'registry/editor': resolve(import.meta.dirname, 'src/registry/editor.ts'),
        'registry/brand': resolve(import.meta.dirname, 'src/registry/brand.ts'),
        'registry/motion': resolve(import.meta.dirname, 'src/registry/motion.ts'),
        'registry/flag': resolve(import.meta.dirname, 'src/registry/flag.ts'),
        'registry/emoji': resolve(import.meta.dirname, 'src/registry/emoji.ts'),
        'registry/filetype': resolve(import.meta.dirname, 'src/registry/filetype.ts'),
      },
      formats: ['es'],
    },
    rollupOptions: {
      external: [
        'solid-js',
        '@solidjs/web',
        '@solidjs/signals',
        /^solid-js\/.+/,
        /^@solidjs\/.+/,
        'iconify-icon',
      ],
    },
    sourcemap: false,
    emptyOutDir: true,
  },
})
