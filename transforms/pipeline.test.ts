import { beforeAll, describe, expect, test } from 'bun:test'
import { mkdtempSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import StyleDictionary from 'style-dictionary'
import type { Config } from 'style-dictionary/types'
import rustConfig from './config.rust.ts'
import swiftConfig from './config.swift.ts'
import webConfig from './config.web.ts'

interface PipelineOutputs {
  css: string
  swift: string
  swiftThemes: string
  rust: string
  rustThemes: string
}

const out: PipelineOutputs = {
  css: '',
  swift: '',
  swiftThemes: '',
  rust: '',
  rustThemes: '',
}

// Restrict platforms to custom formats (`css` / `swift` / `rust`): SD built-in `javascript/es6` deadlocks under `bun:test`.
const retarget = (config: Config, tmp: string, only: string[]): Config => ({
  ...config,
  log: { verbosity: 'silent' },
  platforms: Object.fromEntries(
    Object.entries(config.platforms ?? {})
      .filter(([key]) => only.includes(key))
      .map(([key, platform]) => [key, { ...platform, buildPath: `${path.join(tmp, key)}/` }]),
  ),
})

beforeAll(async () => {
  const tmp = mkdtempSync(path.join(tmpdir(), 'creo-pipeline-'))
  const builds: Array<[Config, string[]]> = [
    [webConfig, ['css']],
    [swiftConfig, ['swift']],
    [rustConfig, ['rust']],
  ]
  for (const [config, only] of builds) {
    const sd = new StyleDictionary(retarget(config, tmp, only))
    await sd.buildAllPlatforms()
  }
  out.css = readFileSync(path.join(tmp, 'css/tokens.css'), 'utf-8')
  out.swift = readFileSync(path.join(tmp, 'swift/Tokens.swift'), 'utf-8')
  out.swiftThemes = readFileSync(path.join(tmp, 'swift/Themes.swift'), 'utf-8')
  out.rust = readFileSync(path.join(tmp, 'rust/tokens.rs'), 'utf-8')
  out.rustThemes = readFileSync(path.join(tmp, 'rust/themes.rs'), 'utf-8')
})

describe('web (tokens.css)', () => {
  test('alpha 付き color が alpha を保持する (scrim 40% / 50%)', () => {
    expect(out.css).toMatch(/--color-surface-scrim: oklch\(0 0 0 \/ 0\.4\)/)
    expect(out.css).toMatch(/--color-surface-scrim-modal: oklch\(0 0 0 \/ 0\.5\)/)
  })

  test('8 theme が全部 emit される (:root default + 7 つの [data-theme])', () => {
    expect(out.css).toMatch(/:root \{/)
    for (const id of [
      'mint-light',
      'sora-light',
      'sora-dark',
      'contrast-light',
      'contrast-dark',
      'oldschool-light',
      'oldschool-dark',
    ]) {
      expect(out.css).toContain(`[data-theme="${id}"]`)
    }
  })

  test('system preference light の逆転 block がある', () => {
    expect(out.css).toMatch(/@media \(prefers-color-scheme: light\)/)
  })

  test('rem 化 policy — 通常 dimension は rem、radius.full (実質無限) は px のまま', () => {
    expect(out.css).toMatch(/--spacing-m: 1rem/)
    expect(out.css).toMatch(/--radius-none: 0;/)
    expect(out.css).toMatch(/--radius-m: calc\(0\.75rem \* var\(--radius-scale, 1\)\)/)
    expect(out.css).toMatch(/--radius-full: 9999px/)
  })

  test('alias が var() 参照のまま生き残る (theme 切替の芋づる追従の前提)', () => {
    expect(out.css).toMatch(/--layout-gap-tight: var\(--spacing-xs\)/)
  })
})

describe('swift (Tokens.swift)', () => {
  test('alpha 付き color が opacity 引数で emit される (#11 の回帰防止)', () => {
    expect(out.swift).toMatch(/colorSurfaceScrim = Color\([^)]*opacity: 0\.4000\)/)
    expect(out.swift).toMatch(/colorSurfaceScrimModal = Color\([^)]*opacity: 0\.5000\)/)
  })

  test('alpha 1 の color は opacity 引数を持たない (diff 最小 policy)', () => {
    const brand = out.swift.match(/colorBrandPrimary = Color\((.*)\)/)
    expect(brand).not.toBeNull()
    expect(brand?.[1]).not.toContain('opacity')
  })

  test('duration は TimeInterval (秒) — "80ms" String に戻っていない (#8 の回帰防止)', () => {
    expect(out.swift).toMatch(/motionDurationInstant: TimeInterval = 0\.08/)
    expect(out.swift).not.toMatch(/String = "\d+ms"/)
  })

  test('flat 定数の theme は mint-dark のみ (themes segment が ident に漏れない)', () => {
    expect(out.swift).not.toMatch(/colorThemes/)
  })

  test('Swift ident 規約 — 数字始まりの ident が無い', () => {
    expect(out.swift).not.toMatch(/static let \d/)
  })
})

describe('swift (Themes.swift — CreoTheme 8 preset)', () => {
  test('8 preset が全部 emit される (4 family × light/dark)', () => {
    for (const name of [
      'mintDark',
      'mintLight',
      'soraDark',
      'soraLight',
      'contrastDark',
      'contrastLight',
      'oldschoolDark',
      'oldschoolLight',
    ]) {
      expect(out.swiftThemes).toMatch(new RegExp(`static let ${name} = CreoTheme\\(`))
    }
    expect(out.swiftThemes).toMatch(/enum CreoThemeFamily/)
  })

  test('mintDark preset は flat 定数 (Tokens.swift) と同一の Color literal', () => {
    const flat = out.swift.match(/colorBrandPrimary = (Color\([^)]+\))/)?.[1]
    const preset = out.swiftThemes.match(
      /static let mintDark = CreoTheme\([\s\S]*?brandPrimary: (Color\([^)]+\))/,
    )?.[1]
    expect(preset).toBeDefined()
    expect(preset).toBe(flat)
  })

  test('alpha 付き slot (shadow / focus halo) が opacity を保持する', () => {
    expect(out.swiftThemes).toMatch(/shadowBase: Color\([^)]*opacity: 0\.3000\)/)
    expect(out.swiftThemes).toMatch(/focusRingHalo: Color\([^)]*opacity: 0\.1800\)/)
  })

  test('gradient slot は struct から除外される (CSS 文字列を持ち込まない)', () => {
    expect(out.swiftThemes).not.toContain('linear-gradient')
    expect(out.swiftThemes).not.toMatch(/gradientHero/)
  })
})

describe('rust (tokens.rs)', () => {
  test('include! 制約 — inner attribute / inner doc が無い (CLAUDE.md)', () => {
    expect(out.rust).not.toContain('#![')
    expect(out.rust).not.toMatch(/^\/\/!/m)
  })

  test('SCREAMING_SNAKE 命名で emit される', () => {
    expect(out.rust).toMatch(/pub const COLOR_BRAND_PRIMARY: Rgb/)
  })

  test('theme は mint-dark のみ', () => {
    expect(out.rust).not.toMatch(/COLOR_THEMES/)
  })

  test('alpha 付き color が Rgb::with_alpha で emit される (scrim 40% / 50%)', () => {
    expect(out.rust).toMatch(/COLOR_SURFACE_SCRIM: Rgb = Rgb::with_alpha\(0, 0, 0, 102\)/)
    expect(out.rust).toMatch(/COLOR_SURFACE_SCRIM_MODAL: Rgb = Rgb::with_alpha\(0, 0, 0, 128\)/)
  })

  test('alpha 1 の color は Rgb::new のまま (diff 最小 policy)', () => {
    expect(out.rust).toMatch(/COLOR_BRAND_PRIMARY: Rgb = Rgb::new\(/)
    expect(out.rust).not.toMatch(/COLOR_BRAND_PRIMARY: Rgb = Rgb::with_alpha/)
  })
})

describe('rust (themes.rs — CreoTheme 8 preset)', () => {
  test('include! 制約 — inner attribute / inner doc が無い', () => {
    expect(out.rustThemes).not.toContain('#![')
    expect(out.rustThemes).not.toMatch(/^\/\/!/m)
  })

  test('8 preset が全部 emit される (4 family × light/dark)', () => {
    for (const name of [
      'MINT_DARK',
      'MINT_LIGHT',
      'SORA_DARK',
      'SORA_LIGHT',
      'CONTRAST_DARK',
      'CONTRAST_LIGHT',
      'OLDSCHOOL_DARK',
      'OLDSCHOOL_LIGHT',
    ]) {
      expect(out.rustThemes).toMatch(new RegExp(`pub const ${name}: Self = Self \\{`))
    }
    expect(out.rustThemes).toMatch(/pub enum CreoThemeId/)
    expect(out.rustThemes).toMatch(/pub enum CreoThemeFamily/)
  })

  test('MINT_DARK preset は flat 定数 (tokens.rs) と同一の Rgb literal', () => {
    const flat = out.rust.match(/COLOR_BRAND_PRIMARY: Rgb = (Rgb::new\([^)]+\))/)?.[1]
    const preset = out.rustThemes.match(
      /pub const MINT_DARK: Self = Self \{[\s\S]*?brand_primary: (Rgb::new\([^)]+\))/,
    )?.[1]
    expect(preset).toBeDefined()
    expect(preset).toBe(flat)
  })

  test('alpha 付き slot (shadow / focus halo) が Rgb::with_alpha で保持され gradient は除外される', () => {
    expect(out.rustThemes).toMatch(/shadow_base: Rgb::with_alpha\(/)
    expect(out.rustThemes).toMatch(/focus_ring_halo: Rgb::with_alpha\(/)
    expect(out.rustThemes).not.toContain('linear-gradient')
  })
})

describe('cross-platform 整合', () => {
  test('spacing.m が 3 platform で同じ実値 (web は rem、swift/rust は px)', () => {
    const rem = Number.parseFloat(out.css.match(/--spacing-m: ([\d.]+)rem/)?.[1] ?? 'NaN')
    const swift = Number.parseFloat(out.swift.match(/spacingM: CGFloat = ([\d.]+)/)?.[1] ?? 'NaN')
    const rust = Number.parseFloat(out.rust.match(/SPACING_M: f32 = ([\d.]+)/)?.[1] ?? 'NaN')
    expect(rem * 16).toBe(swift)
    expect(swift).toBe(rust)
  })

  test('layout.target.tap (44pt Apple HIG) が swift / rust で一致', () => {
    const swift = Number.parseFloat(
      out.swift.match(/layoutTargetTap: CGFloat = ([\d.]+)/)?.[1] ?? 'NaN',
    )
    const rust = Number.parseFloat(
      out.rust.match(/LAYOUT_TARGET_TAP: f32 = ([\d.]+)/)?.[1] ?? 'NaN',
    )
    expect(swift).toBe(44)
    expect(rust).toBe(44)
  })
})
