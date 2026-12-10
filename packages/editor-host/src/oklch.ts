/** OKLCH color channels (l: 0..1, c: >=0, h: 0..360 deg, a: 0..1). */
export interface Oklch {
  l: number
  c: number
  h: number
  a: number
}

export const OKLCH_C_MAX = 0.4

const OKLCH_RE = /^oklch\(\s*([\d.]+%?)\s+([\d.]+)\s+([\d.]+)(?:deg)?\s*(?:\/\s*([\d.]+%?)\s*)?\)$/i

/** Parses an `oklch(...)` CSS string, or returns null for non-OKLCH colors. */
export function parseOklch(value: string): Oklch | null {
  const m = value.trim().match(OKLCH_RE)
  if (!m) return null
  const percent = (raw: string): number =>
    raw.endsWith('%') ? Number.parseFloat(raw) / 100 : Number.parseFloat(raw)
  const l = percent(m[1])
  const c = Number.parseFloat(m[2])
  const h = Number.parseFloat(m[3])
  const a = m[4] === undefined ? 1 : percent(m[4])
  if (![l, c, h, a].every(Number.isFinite)) return null
  return { l, c, h, a }
}

function round(value: number, digits: number): number {
  return Number(value.toFixed(digits))
}

/** Formats Oklch as `oklch(l c h)` (or `oklch(l c h / a)` when a < 1). */
export function formatOklch(o: Oklch): string {
  const l = round(clamp(o.l, 0, 1), 4)
  const c = round(Math.max(0, o.c), 4)
  const h = round(((o.h % 360) + 360) % 360, 1)
  const a = round(clamp(o.a, 0, 1), 3)
  return a < 1 ? `oklch(${l} ${c} ${h} / ${a})` : `oklch(${l} ${c} ${h})`
}

function clamp(v: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, v))
}

export type OklchChannel = 'l' | 'c' | 'h' | 'a'

/** Builds a CSS linear-gradient string sweeping `channel` across its range. */
export function oklchTrackGradient(channel: OklchChannel, current: Oklch): string {
  const steps = channel === 'h' ? 12 : 6
  const stops: string[] = []
  for (let i = 0; i <= steps; i++) {
    const t = i / steps
    const v: Oklch = { ...current, a: channel === 'a' ? t : 1 }
    if (channel === 'l') v.l = t
    else if (channel === 'c') v.c = t * OKLCH_C_MAX
    else if (channel === 'h') v.h = t * 360
    stops.push(`${formatOklch(v)} ${round(t * 100, 1)}%`)
  }
  return `linear-gradient(to right, ${stops.join(', ')})`
}
