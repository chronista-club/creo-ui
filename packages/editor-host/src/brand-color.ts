export interface OklchColor {
  readonly l: number
  readonly c: number
  readonly h: number
  readonly alpha?: number
}

export const BRAND_COLOR_VARS = [
  '--color-brand-primary',
  '--color-brand-primary-hover',
  '--color-brand-primary-active',
  '--color-brand-primary-subtle',
  '--color-brand-secondary',
  '--color-brand-secondary-hover',
  '--color-brand-secondary-active',
  '--color-brand-secondary-subtle',
] as const

export const SURFACE_COLOR_VARS = [
  '--color-surface-bg-base',
  '--color-surface-bg-subtle',
  '--color-surface-bg-emphasis',
  '--color-surface-surface',
  '--color-surface-border',
  '--color-surface-border-subtle',
  '--color-surface-scrim',
  '--color-surface-scrim-modal',
] as const

const OKLCH_RE = /^oklch\(\s*(-?[\d.]+%?)\s+(-?[\d.]+)\s+(-?[\d.]+)(?:\s*\/\s*(-?[\d.]+%?))?\s*\)$/

const num = (raw: string): number =>
  raw.endsWith('%') ? Number.parseFloat(raw) / 100 : Number.parseFloat(raw)

export function parseOklch(value: string): OklchColor | null {
  const m = OKLCH_RE.exec(value.trim())
  if (!m) return null
  const color: OklchColor = { l: num(m[1]), c: num(m[2]), h: Number.parseFloat(m[3]) }
  if (m[4] !== undefined) return { ...color, alpha: num(m[4]) }
  return color
}

const round = (x: number): number => Number(x.toFixed(4))

export function formatOklch(color: OklchColor): string {
  const base = `${round(color.l)} ${round(color.c)} ${round(color.h)}`
  return color.alpha === undefined ? `oklch(${base})` : `oklch(${base} / ${round(color.alpha)})`
}

export function adjustOklch(color: OklchColor, hueShift: number, chromaScale: number): OklchColor {
  const h = (((color.h + hueShift) % 360) + 360) % 360
  const c = Math.max(0, color.c * chromaScale)
  return { ...color, h, c }
}

export interface OklchColorControl {
  readonly baseHue: number
  setHue(absoluteHue: number): void
  setChromaScale(scale: number): void
}

const FALLBACK_HUE = 160

export function createOklchColorControl(
  vars: readonly string[],
  baseVar: string,
): OklchColorControl {
  let baseHue = FALLBACK_HUE
  if (typeof document !== 'undefined') {
    const raw = getComputedStyle(document.documentElement).getPropertyValue(baseVar)
    const parsed = parseOklch(raw)
    if (parsed) baseHue = parsed.h
  }

  // Capture base OKLCH once before inline writes so repeated adjustments don't compound deltas.
  let bases: ReadonlyMap<string, OklchColor> | null = null
  let hueShift = 0
  let chromaScale = 1

  const capture = (): ReadonlyMap<string, OklchColor> => {
    const map = new Map<string, OklchColor>()
    const style = getComputedStyle(document.documentElement)
    for (const name of vars) {
      const parsed = parseOklch(style.getPropertyValue(name))
      if (parsed) map.set(name, parsed)
    }
    return map
  }

  const writeAll = (): void => {
    if (typeof document === 'undefined') return
    const rootStyle = document.documentElement.style
    if (hueShift === 0 && chromaScale === 1) {
      for (const name of vars) rootStyle.removeProperty(name)
      return
    }
    // Retry empty captures when localStorage restore races ahead of stylesheet load.
    if (!bases || bases.size === 0) bases = capture()
    for (const [name, color] of bases) {
      rootStyle.setProperty(name, formatOklch(adjustOklch(color, hueShift, chromaScale)))
    }
  }

  return {
    baseHue,
    setHue(absoluteHue) {
      hueShift = absoluteHue - baseHue
      writeAll()
    },
    setChromaScale(scale) {
      chromaScale = scale
      writeAll()
    },
  }
}
