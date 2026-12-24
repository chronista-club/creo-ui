import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import {
  deriveThemeFromProtocol,
  formatThemeProtocolKdl,
  PROTOCOL_SLOTS,
  parseThemeProtocolKdl,
  recommendRolesForPalette,
  toDtcgThemeJson,
} from './protocol-compiler.ts'

const ROOT = path.resolve(import.meta.dirname, '..')

describe('Creo Theme Protocol v1 (KDL SSOT)', () => {
  test('all 6 built-in KDL manifests parse, round-trip, and emit 52 color slots + hero gradient', () => {
    for (const id of ['mint', 'sora', 'contrast', 'oldschool', 'tale', 'ichimi']) {
      const kdl = readFileSync(path.join(ROOT, `protocol/themes/${id}.kdl`), 'utf8')
      const spec = parseThemeProtocolKdl(kdl)
      expect(spec.id).toBe(id)
      expect(spec.palette).toHaveLength(5)

      const reparsed = parseThemeProtocolKdl(formatThemeProtocolKdl(spec))
      expect(reparsed).toEqual(spec)

      for (const mode of ['dark', 'light'] as const) {
        const derived = deriveThemeFromProtocol(spec, mode)
        expect(derived.slots.size).toBe(PROTOCOL_SLOTS.length)
        expect(derived.slots.get('palette.c1')).toMatch(/^oklch\(/)
        expect(derived.slots.get('palette.c5')).toMatch(/^oklch\(/)
        expect(derived.slots.get('brand.tertiary')).toMatch(/^oklch\(/)
        expect(derived.heroGradient).toContain('linear-gradient(')

        const dtcg = JSON.parse(toDtcgThemeJson(`${id}-${mode}`, derived))
        const themeObj = dtcg.color.themes[`${id}-${mode}`]
        expect(Object.keys(themeObj.palette)).toEqual(['c1', 'c2', 'c3', 'c4', 'c5'])
        expect(themeObj.brand.tertiary.$value).toMatch(/^oklch\(/)
      }
    }
  })

  test('recommendRolesForPalette assigns darkest low-chroma to canvas, lightest contrast to ink, and vivid hues to accents', () => {
    const palette = [
      { l: 0.75, c: 0.16, h: 160, a: 1 }, // vivid mint
      { l: 0.14, c: 0.02, h: 260, a: 1 }, // dark slate
      { l: 0.7, c: 0.14, h: 300, a: 1 }, // violet
      { l: 0.96, c: 0.01, h: 260, a: 1 }, // light ink
      { l: 0.74, c: 0.11, h: 195, a: 1 }, // cyan
    ]
    const roles = recommendRolesForPalette(palette)
    expect(roles.canvas).toBe(1)
    expect(roles.ink).toBe(3)
    expect(roles.primary).toBe(0)
    expect(roles.secondary).toBe(2)
    expect(roles.tertiary).toBe(4)
  })

  test('KDL escaping preserves newlines/control chars and rejects bad slugs or unknown override slots', () => {
    const base = parseThemeProtocolKdl(
      readFileSync(path.join(ROOT, 'protocol/themes/mint.kdl'), 'utf8'),
    )
    base.flavor = 'Line 1\nLine 2\t"quote"\x07'
    const roundtripped = parseThemeProtocolKdl(formatThemeProtocolKdl(base))
    expect(roundtripped.flavor).toBe(base.flavor)

    expect(() =>
      parseThemeProtocolKdl(
        'theme "../evil" {\n  palette { c1 "oklch(0 0 0)" c2 "oklch(0 0 0)" c3 "oklch(0 0 0)" c4 "oklch(0 0 0)" c5 "oklch(0 0 0)" }\n}',
      ),
    ).toThrow()
    expect(() =>
      parseThemeProtocolKdl(
        'theme "bad" {\n  palette { c1 "oklch(0 0 0)" c2 "oklch(0 0 0)" c3 "oklch(0 0 0)" c4 "oklch(0 0 0)" c5 "oklch(0 0 0)" }\n  overrides mode="dark" { slot "brand.nonexistent" "oklch(0.5 0.1 100)" }\n}',
      ),
    ).toThrow()
    expect(() =>
      parseThemeProtocolKdl(
        'theme "nan" {\n  palette { c1 "oklch(. . .)" c2 "oklch(0 0 0)" c3 "oklch(0 0 0)" c4 "oklch(0 0 0)" c5 "oklch(0 0 0)" }\n}',
      ),
    ).toThrow()
  })
})
