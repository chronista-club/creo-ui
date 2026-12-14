import { parse as parseKdl } from '@bgotink/kdl'
import { type OklchColor, parseOklch } from './color-utils.ts'

export type ThemeMode = 'dark' | 'light'

export interface NormalizedOklch extends OklchColor {
  a: number
}

export interface RoleBindings {
  canvas: number
  ink: number
  primary: number
  secondary: number
  tertiary: number
}

export interface ThemeTuning {
  contrast: number
  surfaceDepth: number
}

export interface ThemeOverrides {
  dark: Record<string, string>
  light: Record<string, string>
}

export interface ThemeProtocolSpec {
  id: string
  name: string
  flavor: string
  palette: NormalizedOklch[]
  roles: RoleBindings
  tuning: ThemeTuning
  overrides: ThemeOverrides
}

export interface DerivedTheme {
  mode: ThemeMode
  slots: Map<string, string>
  heroGradient: string
}

/**
 * Canonical 52 color slot definitions (`color.themes.{id}.{group}.{key}`)
 * in exact deterministic order matching Rust `creo_ui::designer::ThemeSlot`.
 */
export const PROTOCOL_SLOTS: ReadonlyArray<readonly [string, string, string]> = [
  // Palette (5 foundational pillars: c1..c5)
  ['palette', 'c1', 'Theme palette pillar 1'],
  ['palette', 'c2', 'Theme palette pillar 2'],
  ['palette', 'c3', 'Theme palette pillar 3'],
  ['palette', 'c4', 'Theme palette pillar 4'],
  ['palette', 'c5', 'Theme palette pillar 5'],
  // Brand (primary / secondary / tertiary × 4 states = 12)
  ['brand', 'primary', 'Brand primary (base)'],
  ['brand', 'primary-hover', 'Brand primary — hover'],
  ['brand', 'primary-active', 'Brand primary — active / pressed'],
  ['brand', 'primary-subtle', 'Brand primary — subtle tint surface'],
  ['brand', 'secondary', 'Brand secondary (base)'],
  ['brand', 'secondary-hover', 'Brand secondary — hover'],
  ['brand', 'secondary-active', 'Brand secondary — active / pressed'],
  ['brand', 'secondary-subtle', 'Brand secondary — subtle tint surface'],
  ['brand', 'tertiary', 'Brand tertiary (base)'],
  ['brand', 'tertiary-hover', 'Brand tertiary — hover'],
  ['brand', 'tertiary-active', 'Brand tertiary — active / pressed'],
  ['brand', 'tertiary-subtle', 'Brand tertiary — subtle tint surface'],
  // Semantic (4 × 5 = 20)
  ['semantic', 'success', 'Semantic success (base)'],
  ['semantic', 'success-hover', 'Semantic success — hover'],
  ['semantic', 'success-active', 'Semantic success — active'],
  ['semantic', 'success-subtle', 'Semantic success — subtle surface'],
  ['semantic', 'success-text', 'Semantic success — text on tinted bg'],
  ['semantic', 'warning', 'Semantic warning (base)'],
  ['semantic', 'warning-hover', 'Semantic warning — hover'],
  ['semantic', 'warning-active', 'Semantic warning — active'],
  ['semantic', 'warning-subtle', 'Semantic warning — subtle surface'],
  ['semantic', 'warning-text', 'Semantic warning — text on tinted bg'],
  ['semantic', 'error', 'Semantic error (base)'],
  ['semantic', 'error-hover', 'Semantic error — hover'],
  ['semantic', 'error-active', 'Semantic error — active'],
  ['semantic', 'error-subtle', 'Semantic error — subtle surface'],
  ['semantic', 'error-text', 'Semantic error — text on tinted bg'],
  ['semantic', 'info', 'Semantic info (base)'],
  ['semantic', 'info-hover', 'Semantic info — hover'],
  ['semantic', 'info-active', 'Semantic info — active'],
  ['semantic', 'info-subtle', 'Semantic info — subtle surface'],
  ['semantic', 'info-text', 'Semantic info — text on tinted bg'],
  // Surface (6)
  ['surface', 'bg-base', 'Root background — page canvas'],
  ['surface', 'bg-subtle', 'Subtle background — panels, sections'],
  ['surface', 'bg-emphasis', 'Emphasized background — highlighted regions'],
  ['surface', 'surface', 'Card / modal / elevated container surface'],
  ['surface', 'border', 'Default border / divider'],
  ['surface', 'border-subtle', 'Subtle border — quiet separators'],
  // Text (5)
  ['text', 'primary', 'Primary foreground text'],
  ['text', 'secondary', 'Secondary text — supporting copy'],
  ['text', 'tertiary', 'Tertiary text — captions, hints'],
  ['text', 'disabled', 'Disabled text'],
  ['text', 'inverse', 'Inverse text — on dark surfaces'],
  // Shadow (2)
  ['shadow', 'base', 'Shadow tint — default'],
  ['shadow', 'strong', 'Shadow tint — strong'],
  // Focus Ring (2)
  ['focus-ring', 'color', 'Focus ring color — outer 2px solid ring'],
  ['focus-ring', 'halo', 'Focus halo — inner 4px subtle bg tint'],
]

export const PROTOCOL_SLOT_KEY_SET: ReadonlySet<string> = new Set(
  PROTOCOL_SLOTS.map(([group, key]) => `${group}.${key}`),
)

export function isValidThemeSlug(id: unknown): id is string {
  return typeof id === 'string' && /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id)
}

export function clamp(v: number, min: number, max: number, fallback = min): number {
  return Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : fallback
}

export function normalizeHue(h: number): number {
  if (!Number.isFinite(h)) return 0
  const rem = ((h % 360) + 360) % 360
  return Math.abs(rem - 360) < 1e-9 || Math.abs(rem) < 1e-9 ? 0 : rem
}

export function fmtNum(v: number, decimals: number): string {
  if (!Number.isFinite(v)) return '0'
  const rounded = Math.abs(v) < 1e-9 ? 0 : v
  const s = rounded.toFixed(decimals)
  if (!s.includes('.')) return s
  const trimmed = s.replace(/0+$/, '').replace(/\.$/, '')
  return trimmed === '-0' || trimmed === '' ? '0' : trimmed
}

export function formatOklch({ l, c, h, a = 1 }: OklchColor): string {
  const ls = fmtNum(clamp(l, 0, 1, 0), 3)
  const cs = fmtNum(Math.max(0, Number.isFinite(c) ? c : 0), 3)
  const hs = fmtNum(normalizeHue(h), 1)
  const alpha = clamp(a, 0, 1, 1)
  if (alpha < 0.9995) {
    return `oklch(${ls} ${cs} ${hs} / ${fmtNum(alpha, 3)})`
  }
  return `oklch(${ls} ${cs} ${hs})`
}

export function mkOklch(l: number, c: number, h: number, a = 1): NormalizedOklch {
  return {
    l: clamp(l, 0, 1, 0),
    c: Math.max(0, Number.isFinite(c) ? c : 0),
    h: normalizeHue(h),
    a: clamp(a, 0, 1, 1),
  }
}

export function parseOklchStrict(str: unknown, ctx = 'color'): NormalizedOklch {
  const p = parseOklch(str)
  if (!p) throw new Error(`Invalid OKLCH in ${ctx}: ${JSON.stringify(str)}`)
  return mkOklch(p.l, p.c, p.h, p.a ?? 1)
}

/**
 * Recommend `{ canvas, ink, primary, secondary, tertiary }` (0-based indices 0..4)
 * from a 5-color OKLCH palette based on lightness & chroma.
 */
export function recommendRolesForPalette(palette: ReadonlyArray<OklchColor>): RoleBindings {
  const idx = [0, 1, 2, 3, 4]
  // Lowest chroma + darkest lightness makes the most natural dark-anchor canvas
  const byCanvasScore = [...idx].sort(
    (a, b) => palette[a].l + palette[a].c * 2.2 - (palette[b].l + palette[b].c * 2.2),
  )
  const canvas = byCanvasScore[0]
  const remAfterCanvas = idx.filter((i) => i !== canvas)
  // Highest lightness separation from canvas + low chroma makes ink
  const byInkScore = [...remAfterCanvas].sort(
    (a, b) =>
      Math.abs(palette[b].l - palette[canvas].l) -
      palette[b].c * 1.5 -
      (Math.abs(palette[a].l - palette[canvas].l) - palette[a].c * 1.5),
  )
  const ink = byInkScore[0]
  // Remaining 3 sorted by chroma descending -> primary, secondary, tertiary
  const accents = remAfterCanvas
    .filter((i) => i !== ink)
    .sort((a, b) => palette[b].c - palette[a].c)
  return {
    canvas,
    ink,
    primary: accents[0] ?? 2,
    secondary: accents[1] ?? 3,
    tertiary: accents[2] ?? 4,
  }
}

/**
 * Parse a `protocol/themes/{id}.kdl` document into a normalized `ThemeProtocolSpec`.
 */
export function parseThemeProtocolKdl(kdlSource: string): ThemeProtocolSpec {
  const doc = parseKdl(kdlSource)
  const themeNode = doc.nodes.find((n) => n.getName() === 'theme')
  if (!themeNode) throw new Error('KDL missing root `theme "<id>"` node')
  const id = String(themeNode.getArgument(0) ?? '').trim()
  if (!isValidThemeSlug(id)) {
    throw new Error(
      `\`theme\` id must be lowercase kebab-case ([a-z0-9-]+), got ${JSON.stringify(id)}`,
    )
  }
  const name = String(themeNode.getProperty('name') ?? id)

  const children = themeNode.children?.nodes ?? []
  const flavorNode = children.find((n) => n.getName() === 'flavor')
  const flavor = flavorNode ? String(flavorNode.getArgument(0) ?? '') : ''

  const paletteNode = children.find((n) => n.getName() === 'palette')
  if (!paletteNode) throw new Error(`Theme "${id}" missing \`palette\` block`)
  const pChildren = paletteNode.children?.nodes ?? []
  const palette = ['c1', 'c2', 'c3', 'c4', 'c5'].map((key) => {
    const cn = pChildren.find((n) => n.getName() === key)
    if (!cn) throw new Error(`Theme "${id}" palette missing \`${key}\``)
    return parseOklchStrict(String(cn.getArgument(0) ?? ''), `${id}.palette.${key}`)
  })

  const rolesNode = children.find((n) => n.getName() === 'roles')
  let roles = recommendRolesForPalette(palette)
  if (rolesNode) {
    const readRole = (key: keyof RoleBindings, fallback: number): number => {
      const raw = rolesNode.getProperty(key)
      if (raw === undefined) return fallback
      const n = Number(raw)
      if (!Number.isInteger(n) || n < 1 || n > 5) {
        throw new Error(`Theme "${id}" roles.${key} must be 1..5 (got ${String(raw)})`)
      }
      return n - 1
    }
    roles = {
      canvas: readRole('canvas', roles.canvas),
      ink: readRole('ink', roles.ink),
      primary: readRole('primary', roles.primary),
      secondary: readRole('secondary', roles.secondary),
      tertiary: readRole('tertiary', roles.tertiary),
    }
  }

  const tuningNode = children.find((n) => n.getName() === 'tuning')
  const contrast = tuningNode
    ? clamp(Number(tuningNode.getProperty('contrast') ?? 1), 0.75, 1.25, 1)
    : 1
  const surfaceDepth = tuningNode
    ? clamp(Number(tuningNode.getProperty('surface-depth') ?? 1), 0.75, 1.25, 1)
    : 1

  const overrides: ThemeOverrides = { dark: {}, light: {} }
  for (const ovNode of children.filter((n) => n.getName() === 'overrides')) {
    const mode = String(ovNode.getProperty('mode') ?? '')
    if (mode !== 'dark' && mode !== 'light') {
      throw new Error(`Theme "${id}" overrides requires mode="dark" or mode="light"`)
    }
    for (const sNode of ovNode.children?.nodes ?? []) {
      if (sNode.getName() !== 'slot') continue
      const slotKey = String(sNode.getArgument(0) ?? '').trim()
      const slotVal = String(sNode.getArgument(1) ?? '').trim()
      if (!slotKey || !slotVal) continue
      if (slotKey !== 'gradient.hero') {
        if (!PROTOCOL_SLOT_KEY_SET.has(slotKey)) {
          throw new Error(`Theme "${id}" overrides.${mode} has unknown slot "${slotKey}"`)
        }
        // Validate OKLCH syntax on color slots
        parseOklchStrict(slotVal, `${id}.overrides.${mode}.${slotKey}`)
      }
      overrides[mode][slotKey] = slotVal
    }
  }

  return {
    id,
    name,
    flavor,
    palette,
    roles,
    tuning: { contrast, surfaceDepth },
    overrides,
  }
}

function kdlEscape(s: string): string {
  let out = ''
  for (const ch of String(s)) {
    const code = ch.codePointAt(0) ?? 0
    if (ch === '\\') out += '\\\\'
    else if (ch === '"') out += '\\"'
    else if (ch === '\n') out += '\\n'
    else if (ch === '\r') out += '\\r'
    else if (ch === '\t') out += '\\t'
    else if (ch === '\b') out += '\\b'
    else if (ch === '\f') out += '\\f'
    else if (code <= 0x1f || code === 0x7f) out += `\\u{${code.toString(16)}}`
    else out += ch
  }
  return out
}

/**
 * Emit canonical KDL v2 text for a `ThemeProtocolSpec`.
 */
export function formatThemeProtocolKdl(spec: ThemeProtocolSpec): string {
  if (!isValidThemeSlug(spec.id)) {
    throw new Error(`Invalid theme slug: ${JSON.stringify(spec.id)}`)
  }
  const lines = [
    '// Creo Theme Protocol v1 — Single Source of Truth',
    `theme "${kdlEscape(spec.id)}" name="${kdlEscape(spec.name ?? spec.id)}" {`,
  ]
  if (spec.flavor) {
    lines.push(`  flavor "${kdlEscape(spec.flavor)}"`)
    lines.push('')
  }
  lines.push('  palette {')
  for (let i = 0; i < 5; i++) {
    lines.push(`    c${i + 1} "${formatOklch(spec.palette[i])}"`)
  }
  lines.push('  }')
  lines.push('')
  const r = spec.roles
  lines.push(
    `  roles canvas=${r.canvas + 1} ink=${r.ink + 1} primary=${r.primary + 1} secondary=${r.secondary + 1} tertiary=${r.tertiary + 1}`,
  )
  lines.push(
    `  tuning contrast=${fmtNum(spec.tuning.contrast, 2)} surface-depth=${fmtNum(spec.tuning.surfaceDepth, 2)}`,
  )

  for (const mode of ['dark', 'light'] as const) {
    const entries = Object.entries(spec.overrides?.[mode] ?? {})
    if (entries.length === 0) {
      lines.push(`  overrides mode="${mode}" {}`)
    } else {
      lines.push('')
      lines.push(`  overrides mode="${mode}" {`)
      for (const [k, v] of entries) {
        lines.push(`    slot "${kdlEscape(k)}" "${kdlEscape(v)}"`)
      }
      lines.push('  }')
    }
  }
  lines.push('}')
  lines.push('')
  return lines.join('\n')
}

/**
 * Pure deterministic derivation of all 52 color slots + `gradient.hero`
 * from a `ThemeProtocolSpec` for `mode` (`'dark' | 'light'`).
 *
 * Kept 100% mathematically identical to `creo_ui::designer::derive_from_protocol`.
 */
export function deriveThemeFromProtocol(spec: ThemeProtocolSpec, mode: ThemeMode): DerivedTheme {
  const p = spec.palette
  const canvas = p[spec.roles.canvas] ?? p[0]
  const ink = p[spec.roles.ink] ?? p[1]
  const pri = p[spec.roles.primary] ?? p[2]
  const sec = p[spec.roles.secondary] ?? p[3]
  const ter = p[spec.roles.tertiary] ?? p[4]

  const cf = clamp(spec.tuning?.contrast ?? 1, 0.75, 1.25, 1)
  const df = clamp(spec.tuning?.surfaceDepth ?? 1, 0.75, 1.25, 1)

  const nh = normalizeHue(canvas.h)
  const nc = clamp(canvas.c, 0, 0.08, 0.02)
  const inkH = ink.c > 0.005 ? normalizeHue(ink.h) : nh

  const slots = new Map<string, string>()
  for (let i = 0; i < 5; i++) {
    slots.set(`palette.c${i + 1}`, formatOklch(p[i]))
  }

  const put = (key: string, l: number, c: number, h: number, a = 1): void => {
    slots.set(key, formatOklch(mkOklch(l, c, h, a)))
  }

  if (mode === 'dark') {
    const baseDarkL = canvas.l <= 0.35 ? clamp(canvas.l, 0.08, 0.25, 0.15) : 0.15
    const bgBaseL = clamp(baseDarkL - (df - 1) * 0.08, 0.08, 0.24, 0.15)
    const bgSubtleL = clamp(bgBaseL + 0.03 * df, 0.11, 0.3, 0.18)
    const surfaceL = clamp(bgBaseL + 0.05 * df, 0.13, 0.34, 0.2)
    const bgEmphasisL = clamp(bgBaseL + 0.13 * df, 0.2, 0.44, 0.28)
    const borderSubtleL = clamp(bgBaseL + 0.1 * cf, 0.18, 0.42, 0.25)
    const borderL = clamp(bgBaseL + 0.15 * cf, 0.22, 0.5, 0.3)

    const baseInkL = ink.l >= 0.75 ? clamp(ink.l, 0.85, 0.99, 0.95) : 0.95
    const textPriL = clamp(baseInkL + (cf - 1) * 0.1, 0.84, 0.99, 0.95)
    const textSecL = clamp(textPriL - 0.2, 0.6, 0.88, 0.75)
    const textTerL = clamp(textPriL - 0.35, 0.45, 0.74, 0.6)
    const textDisL = clamp(textPriL - 0.5, 0.34, 0.58, 0.45)
    const textC = clamp(ink.c, 0, 0.02, 0.01)

    const putBrandDark = (prefix: string, col: OklchColor): void => {
      const l = clamp(clamp(col.l, 0.58, 0.84, 0.72) + (cf - 1) * 0.06, 0.58, 0.88, 0.72)
      const c = clamp(col.c, 0.02, 0.26, 0.12)
      const h = normalizeHue(col.h)
      put(`brand.${prefix}`, l, c, h)
      put(`brand.${prefix}-hover`, Math.min(0.95, l + 0.05), Math.min(0.28, c + 0.01), h)
      put(`brand.${prefix}-active`, Math.max(0.42, l - 0.05), Math.max(0.01, c - 0.01), h)
      put(`brand.${prefix}-subtle`, Math.min(0.32, bgBaseL + 0.1), Math.min(0.07, c * 0.42), h)
    }
    putBrandDark('primary', pri)
    putBrandDark('secondary', sec)
    putBrandDark('tertiary', ter)

    const putSemDark = (
      name: string,
      baseL: number,
      baseC: number,
      hue: number,
      textL: number,
      textC2: number,
    ): void => {
      const l = clamp(baseL + (cf - 1) * 0.06, 0.6, 0.85, baseL)
      const tl = clamp(textL + (cf - 1) * 0.06, 0.75, 0.94, textL)
      put(`semantic.${name}`, l, baseC, hue)
      put(`semantic.${name}-hover`, Math.min(0.95, l + 0.05), baseC + 0.01, hue)
      put(`semantic.${name}-active`, Math.max(0.45, l - 0.05), Math.max(0.02, baseC - 0.01), hue)
      put(
        `semantic.${name}-subtle`,
        Math.min(0.32, bgBaseL + 0.1),
        Math.min(0.06, baseC * 0.38),
        hue,
      )
      put(`semantic.${name}-text`, tl, textC2, hue)
    }
    putSemDark('success', 0.7, 0.15, 145, 0.8, 0.12)
    putSemDark('warning', 0.75, 0.14, 85, 0.85, 0.1)
    putSemDark('error', 0.7, 0.18, 25, 0.85, 0.12)
    putSemDark('info', 0.7, 0.12, 240, 0.85, 0.1)

    put('surface.bg-base', bgBaseL, nc, nh)
    put('surface.bg-subtle', bgSubtleL, nc, nh)
    put('surface.bg-emphasis', bgEmphasisL, nc, nh)
    put('surface.surface', surfaceL, nc, nh)
    put('surface.border', borderL, nc, nh)
    put('surface.border-subtle', borderSubtleL, nc * 0.75, nh)

    put('text.primary', textPriL, textC, inkH)
    put('text.secondary', textSecL, textC, inkH)
    put('text.tertiary', textTerL, textC, inkH)
    put('text.disabled', textDisL, textC, inkH)
    put('text.inverse', bgBaseL, nc, nh)

    put('shadow.base', 0, 0, 0, 0.3)
    put('shadow.strong', 0, 0, 0, 0.5)

    const focusL = clamp(0.85 + (cf - 1) * 0.08, 0.78, 0.94, 0.85)
    const focusC = Math.min(0.24, clamp(pri.c, 0.02, 0.24, 0.12) + 0.02)
    const focusH = normalizeHue(pri.h)
    put('focus-ring.color', focusL, focusC, focusH)
    put('focus-ring.halo', focusL, focusC, focusH, 0.18)
  } else {
    const ncLight = clamp(nc * 0.5, 0, 0.025, 0.01)
    const bgBaseL = clamp(0.99 - (df - 1) * 0.03, 0.94, 1, 0.99)
    const bgSubtleL = clamp(bgBaseL - 0.02 * df, 0.9, 0.99, 0.97)
    const bgEmphasisL = clamp(bgBaseL - 0.09 * df, 0.82, 0.95, 0.9)
    const borderL = clamp(0.88 - (cf - 1) * 0.1, 0.74, 0.93, 0.88)
    const borderSubtleL = clamp(0.92 - (cf - 1) * 0.06, 0.82, 0.96, 0.92)

    const textPriL = clamp(0.2 - (cf - 1) * 0.1, 0.1, 0.3, 0.2)
    const textSecL = clamp(0.4 - (cf - 1) * 0.12, 0.28, 0.52, 0.4)
    const textTerL = clamp(0.55 - (cf - 1) * 0.1, 0.42, 0.66, 0.55)
    const textDisL = clamp(0.7 - (cf - 1) * 0.06, 0.58, 0.78, 0.7)

    const putBrandLight = (prefix: string, col: OklchColor): void => {
      const baseTarget = clamp(col.l - 0.12, 0.48, 0.72, 0.58)
      const l = clamp(baseTarget - (cf - 1) * 0.06, 0.44, 0.75, 0.58)
      const c = clamp(col.c + 0.02, 0.03, 0.26, 0.14)
      const h = normalizeHue(col.h)
      put(`brand.${prefix}`, l, c, h)
      put(`brand.${prefix}-hover`, Math.max(0.32, l - 0.05), Math.min(0.27, c + 0.01), h)
      put(`brand.${prefix}-active`, Math.max(0.28, l - 0.1), Math.min(0.28, c + 0.02), h)
      put(`brand.${prefix}-subtle`, 0.95, 0.05, h)
    }
    putBrandLight('primary', pri)
    putBrandLight('secondary', sec)
    putBrandLight('tertiary', ter)

    const putSemLight = (
      name: string,
      baseL: number,
      baseC: number,
      hue: number,
      textL: number,
      textC2: number,
    ): void => {
      const l = clamp(baseL - (cf - 1) * 0.05, 0.45, 0.78, baseL)
      const tl = clamp(textL - (cf - 1) * 0.06, 0.25, 0.48, textL)
      put(`semantic.${name}`, l, baseC, hue)
      put(`semantic.${name}-hover`, Math.max(0.35, l - 0.05), Math.min(0.25, baseC + 0.01), hue)
      put(`semantic.${name}-active`, Math.max(0.3, l - 0.1), Math.min(0.26, baseC + 0.02), hue)
      put(`semantic.${name}-subtle`, 0.95, 0.05, hue)
      put(`semantic.${name}-text`, tl, textC2, hue)
    }
    putSemLight('success', 0.62, 0.17, 145, 0.35, 0.12)
    putSemLight('warning', 0.72, 0.16, 85, 0.4, 0.12)
    putSemLight('error', 0.6, 0.2, 25, 0.38, 0.14)
    putSemLight('info', 0.6, 0.15, 240, 0.38, 0.12)

    put('surface.bg-base', bgBaseL, ncLight * 0.3, nh)
    put('surface.bg-subtle', bgSubtleL, ncLight * 0.5, nh)
    put('surface.bg-emphasis', bgEmphasisL, ncLight, nh)
    put('surface.surface', 1, 0, nh)
    put('surface.border', borderL, ncLight, nh)
    put('surface.border-subtle', borderSubtleL, ncLight * 0.5, nh)

    put('text.primary', textPriL, Math.min(0.025, ncLight * 1.5), inkH)
    put('text.secondary', textSecL, Math.min(0.025, ncLight * 1.5), inkH)
    put('text.tertiary', textTerL, ncLight, inkH)
    put('text.disabled', textDisL, ncLight, inkH)
    put('text.inverse', 0.98, 0, nh)

    put('shadow.base', 0.2, ncLight, nh, 0.08)
    put('shadow.strong', 0.2, ncLight, nh, 0.15)

    const focusL = clamp(0.45 - (cf - 1) * 0.06, 0.34, 0.55, 0.45)
    const focusC = Math.min(0.24, clamp(pri.c, 0.02, 0.24, 0.12) + 0.04)
    const focusH = normalizeHue(pri.h)
    put('focus-ring.color', focusL, focusC, focusH)
    put('focus-ring.halo', focusL, focusC, focusH, 0.18)
  }

  const h1 = normalizeHue(pri.h)
  const h2 = normalizeHue(ter.h)
  const h3 = normalizeHue(sec.h)
  let heroGradient =
    mode === 'dark'
      ? `linear-gradient(135deg, ${formatOklch(mkOklch(0.2, 0.04, h1))} 0%, ${formatOklch(mkOklch(0.18, 0.03, h2))} 50%, ${formatOklch(mkOklch(0.22, 0.05, h3))} 100%)`
      : `linear-gradient(135deg, ${formatOklch(mkOklch(0.92, 0.08, h1))} 0%, ${formatOklch(mkOklch(0.94, 0.06, h2))} 50%, ${formatOklch(mkOklch(0.9, 0.1, h3))} 100%)`

  const modeOv = spec.overrides?.[mode] ?? {}
  for (const [k, v] of Object.entries(modeOv)) {
    if (k === 'gradient.hero') {
      heroGradient = v
    } else if (slots.has(k)) {
      slots.set(k, formatOklch(parseOklchStrict(v, `override.${k}`)))
    }
  }

  return { mode, slots, heroGradient }
}

interface DtcgLeaf {
  $value: string | undefined
  $type: 'color'
  $description: string
}

/**
 * Emit W3C DTCG JSON (`tokens/color/themes/{themeId}.json`) from a derived theme.
 */
export function toDtcgThemeJson(themeId: string, derived: DerivedTheme): string {
  if (!isValidThemeSlug(themeId)) {
    throw new Error(`Invalid DTCG themeId: ${JSON.stringify(themeId)}`)
  }
  const themeObj: Record<string, Record<string, DtcgLeaf>> = {}
  for (const [group, key, desc] of PROTOCOL_SLOTS) {
    if (!themeObj[group]) themeObj[group] = {}
    themeObj[group][key] = {
      $value: derived.slots.get(`${group}.${key}`),
      $type: 'color',
      $description: desc,
    }
  }
  themeObj.gradient = {
    hero: {
      $value: derived.heroGradient,
      $type: 'color',
      $description: 'Hero gradient — marketing / splash surfaces',
    },
  }
  return `${JSON.stringify({ color: { themes: { [themeId]: themeObj } } }, null, 2)}\n`
}
