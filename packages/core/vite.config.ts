import { resolve } from 'node:path'
import solid from '@solidjs/vite-plugin'
import { defineConfig } from 'vite'
import dts from 'vite-plugin-dts'

export default defineConfig({
  plugins: [
    solid(),
    dts({
      tsconfigPath: './tsconfig.build.json',
      entryRoot: 'src',
      include: [
        'src/shells/**/*.ts',
        'src/shells/**/*.tsx',
        'src/controls/**/*.ts',
        'src/controls/**/*.tsx',
        'src/global.d.ts',
      ],
      exclude: [
        'src/shells/**/*.test.ts',
        'src/shells/**/*.test.tsx',
        'src/controls/**/*.test.ts',
        'src/controls/**/*.test.tsx',
      ],
      rollupTypes: false,
    }),
  ],
  build: {
    target: 'es2022',
    lib: {
      entry: {
        'shells/index': resolve(import.meta.dirname, 'src/shells/index.ts'),
        'controls/index': resolve(import.meta.dirname, 'src/controls/index.ts'),
      },
      formats: ['es'],
    },
    rollupOptions: {
      external: ['solid-js', '@solidjs/web', '@solidjs/signals', /^solid-js\/.+/, /^@solidjs\/.+/],
      output: {
        preserveModules: false,
        entryFileNames: '[name].js',
        assetFileNames: (assetInfo) => {
          if (assetInfo.name?.endsWith('.css')) return 'shells/index.css'
          return 'shells/[name][extname]'
        },
      },
    },
    // Style Dictionary 生成済みの dist/*.css を消さないため false 必須
    emptyOutDir: false,
    sourcemap: false,
    cssCodeSplit: false,
  },
  css: {
    modules: {
      generateScopedName: 'creo-shell-[hash:base64:5]',
    },
  },
})
