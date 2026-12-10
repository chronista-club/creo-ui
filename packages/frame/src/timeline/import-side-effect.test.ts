// Solid の `onPointer*` は module 評価時に `delegateEvents` で `document` を触り SSR で落ちるため、出力に含まれないことを検証
import { describe, expect, it } from 'bun:test'
import { resolve } from 'node:path'
import solid from '@solidjs/vite-plugin'
import { build, type Rollup } from 'vite'

describe('timeline — import に副作用が無い', () => {
  it('inspector のビルド出力に delegateEvents の呼び出しが無い', async () => {
    const out = (await build({
      configFile: false,
      logLevel: 'silent',
      plugins: [solid()],
      build: {
        write: false,
        minify: false,
        lib: { entry: resolve(import.meta.dir, 'inspector.tsx'), formats: ['es'] },
        rollupOptions: { external: [/^solid-js/, /^@solidjs\//] },
      },
    })) as Rollup.RollupOutput[]
    const code = out
      .flatMap((o) => o.output)
      .map((chunk) => ('code' in chunk ? chunk.code : ''))
      .join('\n')
    expect(code).toContain('TimelineInspector')
    expect(code).not.toMatch(/delegateEvents\(/)
  }, 20_000)
})
