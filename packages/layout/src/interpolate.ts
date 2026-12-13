import type { Rect, ResolvedMap, ResolvedPane } from './types'

const lerp = (a: number, b: number, t: number): number => a + (b - a) * t

function collapse(rect: Rect): Rect {
  return { x: rect.x + rect.w / 2, y: rect.y + rect.h / 2, w: 0, h: 0 }
}

function ghostOf(present: ResolvedPane): ResolvedPane {
  return { rect: collapse(present.rect), attention: 0, floating: present.floating }
}

/** Linearly interpolates two `ResolvedMap`s at `t in [0, 1]`, collapsing panes absent from either side to their counterpart's center. */
export function interpolate(a: ResolvedMap, b: ResolvedMap, t: number): ResolvedMap {
  // Math.min/max pass NaN through; fall back to 1 (jump) on non-finite t (e.g. 0/0 duration).
  const clamped = Number.isFinite(t) ? Math.min(1, Math.max(0, t)) : 1
  if (clamped === 0) return a
  if (clamped === 1) return b

  const out: Record<string, ResolvedPane> = {}
  const ids = new Set([...Object.keys(a), ...Object.keys(b)])
  for (const id of ids) {
    const fromB = b[id]
    const fromA = a[id]
    const pa = fromA ?? ghostOf(fromB as ResolvedPane)
    const pb = fromB ?? ghostOf(fromA as ResolvedPane)
    out[id] = {
      rect: {
        x: lerp(pa.rect.x, pb.rect.x, clamped),
        y: lerp(pa.rect.y, pb.rect.y, clamped),
        w: lerp(pa.rect.w, pb.rect.w, clamped),
        h: lerp(pa.rect.h, pb.rect.h, clamped),
      },
      attention: lerp(pa.attention, pb.attention, clamped),
      floating: clamped < 0.5 ? pa.floating : pb.floating,
    }
  }
  return out
}
