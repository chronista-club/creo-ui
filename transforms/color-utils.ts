export interface OklchColor {
  l: number
  c: number
  h: number
  a?: number
}

export interface OklabColor {
  L: number
  a_: number
  b_: number
}

export type RgbTuple = [number, number, number]
export type WcagLevel = 'AAA' | 'AA' | 'AAlarge' | 'fail'

/** `"oklch(L C H [/ A])"` → `{ l, c, h, a? }` (無効な入力は `null`) */
export function parseOklch(str: unknown): OklchColor | null {
  if (typeof str !== 'string') return null
  const m = str.match(
    /^\s*oklch\(\s*([-\d.]+(?:e-?\d+)?)\s+([-\d.]+(?:e-?\d+)?)\s+([-\d.]+(?:e-?\d+)?)(?:\s*\/\s*([-\d.]+(?:e-?\d+)?))?\s*\)\s*$/i,
  )
  if (!m) return null
  const result: OklchColor = {
    l: Number.parseFloat(m[1]),
    c: Number.parseFloat(m[2]),
    h: Number.parseFloat(m[3]),
  }
  if (!Number.isFinite(result.l) || !Number.isFinite(result.c) || !Number.isFinite(result.h)) {
    return null
  }
  if (m[4] !== undefined) {
    result.a = Number.parseFloat(m[4])
    if (!Number.isFinite(result.a)) return null
  }
  return result
}

/** OKLCH → Oklab */
export function oklchToOklab({ l, c, h }: Pick<OklchColor, 'l' | 'c' | 'h'>): OklabColor {
  const hRad = (h * Math.PI) / 180
  return {
    L: l,
    a_: c * Math.cos(hRad),
    b_: c * Math.sin(hRad),
  }
}

/** Oklab → Linear sRGB `[r, g, b]` (gamut 外では 0-1 を超え得る) */
export function oklabToLinearSrgb({ L, a_, b_ }: OklabColor): RgbTuple {
  const l_ = L + 0.3963377774 * a_ + 0.2158037573 * b_
  const m_ = L - 0.1055613458 * a_ - 0.0638541728 * b_
  const s_ = L - 0.0894841775 * a_ - 1.291485548 * b_
  const l = l_ ** 3
  const m = m_ ** 3
  const s = s_ ** 3
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ]
}

/** Linear sRGB → sRGB (gamma エンコード、0-1 にクランプ) */
export function linearToSrgb(x: number): number {
  const clamped = x <= 0 ? 0 : x >= 1 ? 1 : x
  return clamped <= 0.0031308 ? 12.92 * clamped : 1.055 * clamped ** (1 / 2.4) - 0.055
}

function toByte(x: number): string {
  return Math.round(Math.max(0, Math.min(1, x)) * 255)
    .toString(16)
    .padStart(2, '0')
}

/** OKLCH object → `"#rrggbb"` (`a < 1` なら `"#rrggbbaa"`, sRGB クランプ) */
export function oklchToHex({ l, c, h, a }: OklchColor): string {
  const { L, a_, b_ } = oklchToOklab({ l, c, h })
  const [lr, lg, lb] = oklabToLinearSrgb({ L, a_, b_ })
  const r = linearToSrgb(lr)
  const g = linearToSrgb(lg)
  const b = linearToSrgb(lb)
  const hex = `#${toByte(r)}${toByte(g)}${toByte(b)}`
  if (a !== undefined && a < 1) return hex + toByte(a)
  return hex
}

/** OKLCH string → hex。parse 失敗時は Error を throw */
export function oklchStringToHex(str: unknown): string {
  const parsed = parseOklch(str)
  if (!parsed) throw new Error(`Invalid OKLCH string: ${JSON.stringify(str)}`)
  return oklchToHex(parsed)
}

/** OKLCH object → [r, g, b] 0-255 */
export function oklchToRgb255({ l, c, h, a }: OklchColor): RgbTuple {
  const [hexR, hexG, hexB] = hexToRgb255(oklchToHex({ l, c, h, a }))
  return [hexR, hexG, hexB]
}

/** `"#rrggbb"` or `"#rgb"` → `[r, g, b]` (0-255, alpha は無視) */
export function hexToRgb255(hex: string): RgbTuple {
  const h = String(hex).replace('#', '')
  const expanded =
    h.length === 3
      ? h
          .split('')
          .map((c) => c + c)
          .join('')
      : h.slice(0, 6)
  return [
    Number.parseInt(expanded.slice(0, 2), 16),
    Number.parseInt(expanded.slice(2, 4), 16),
    Number.parseInt(expanded.slice(4, 6), 16),
  ]
}

/** `"#rrggbb"` or `"#rgb"` → `[r, g, b]` (0-1) */
export function hexToRgb01(hex: string): RgbTuple {
  const [r, g, b] = hexToRgb255(hex)
  return [r / 255, g / 255, b / 255]
}

/** sRGB `[r, g, b]` (0-255) → relative luminance (0-1, WCAG 2.1 §1.4.3) */
export function relativeLuminance([r, g, b]: RgbTuple): number {
  const linearize = (channel: number): number => {
    const x = channel / 255
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
}

/** sRGB `[r, g, b]` (0-255) 2 色の contrast ratio (1-21) */
export function contrastRatio(colorA: RgbTuple, colorB: RgbTuple): number {
  const la = relativeLuminance(colorA)
  const lb = relativeLuminance(colorB)
  const bright = Math.max(la, lb)
  const dark = Math.min(la, lb)
  return (bright + 0.05) / (dark + 0.05)
}

/** Contrast ratio → `'AAA'` (>=7) | `'AA'` (>=4.5) | `'AAlarge'` (>=3) | `'fail'` */
export function wcagLevel(ratio: number): WcagLevel {
  if (ratio >= 7) return 'AAA'
  if (ratio >= 4.5) return 'AA'
  if (ratio >= 3) return 'AAlarge'
  return 'fail'
}

/** 2 つの OKLCH string 間の contrast ratio */
export function oklchStringContrastRatio(a: string, b: string): number {
  const rgbA = hexToRgb255(oklchStringToHex(a))
  const rgbB = hexToRgb255(oklchStringToHex(b))
  return contrastRatio(rgbA, rgbB)
}

/** OKLCH 空間で 2 色を補間 (`t` in `[0, 1]`, hue は shortest-path) */
export function mixOklch(a: OklchColor, b: OklchColor, t: number): OklchColor {
  const clamp = Math.max(0, Math.min(1, t))
  let h1 = a.h
  let h2 = b.h
  const diff = h2 - h1
  if (diff > 180) h1 += 360
  else if (diff < -180) h2 += 360
  return {
    l: a.l + (b.l - a.l) * clamp,
    c: a.c + (b.c - a.c) * clamp,
    h: (h1 + (h2 - h1) * clamp + 360) % 360,
    a: a.a !== undefined && b.a !== undefined ? a.a + (b.a - a.a) * clamp : undefined,
  }
}
