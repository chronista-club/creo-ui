import { memberIds } from './structure'
import type { Layout, ResolvedMap, ResolvedPane } from './types'

export interface ResolveOptions {
  /** Perceptual mapping `raw -> effective` (`taper(x) > 0` for `x > 0`). */
  taper?: (raw: number) => number
}

const identity = (n: number): number => n

/** Resolves `Layout` into normalized `[0, 1]` pane rectangles (max-aggregated columns, clamped locks, centered floats). */
export function resolve(layout: Layout, options: ResolveOptions = {}): ResolvedMap {
  const taper = options.taper ?? identity
  const att = layout.attention

  // Collapse NaN/Infinity/<=0 to 0 so untrusted inputs cannot poison sibling xCursor coordinates.
  const eff = (id: string): number => {
    const raw = att[id] ?? 0
    if (!Number.isFinite(raw) || raw <= 0) return 0
    const tapered = taper(raw)
    return Number.isFinite(tapered) && tapered > 0 ? tapered : 0
  }

  const members = new Set(memberIds(layout.structure))

  let globalSum = 0
  for (const id of Object.keys(att)) {
    globalSum += eff(id)
  }

  const colEffs = layout.structure.columns.map((col) =>
    col.panes.reduce((m, p) => Math.max(m, eff(p)), 0),
  )

  const locks = layout.locks ?? {}
  const colLocks = layout.structure.columns.map((col, ci) => {
    if ((colEffs[ci] ?? 0) <= 0) return 0
    return col.panes.reduce((m, p) => {
      const v = locks[p] ?? 0
      return Number.isFinite(v) && v > 0 ? Math.max(m, Math.min(v, 1)) : m
    }, 0)
  })
  const lockSumRaw = colLocks.reduce((s, v) => s + v, 0)
  const unlockedEffSum = colEffs.reduce((s, v, ci) => ((colLocks[ci] ?? 0) > 0 ? s : s + v), 0)
  const lockScale =
    lockSumRaw <= 0 ? 0 : unlockedEffSum > 0 ? Math.min(1, 1 / lockSumRaw) : 1 / lockSumRaw
  const remaining = Math.max(0, 1 - lockSumRaw * lockScale)

  const out: Record<string, ResolvedPane> = {}

  let xCursor = 0
  layout.structure.columns.forEach((col, ci) => {
    const colEff = colEffs[ci] ?? 0
    const visible = colEff > 0
    const colLock = (colLocks[ci] ?? 0) * lockScale
    const colW = !visible
      ? 0
      : colLock > 0
        ? colLock
        : unlockedEffSum > 0
          ? remaining * (colEff / unlockedEffSum)
          : 0
    const colX = xCursor
    const sumH = col.panes.reduce((s, p) => s + eff(p), 0)
    let yCursor = 0
    for (const p of col.panes) {
      const e = eff(p)
      if (e > 0 && sumH > 0) {
        const h = e / sumH
        out[p] = {
          rect: { x: colX, y: yCursor, w: colW, h },
          attention: globalSum > 0 ? e / globalSum : 0,
          floating: false,
        }
        yCursor += h
      } else {
        out[p] = {
          rect: { x: colX, y: yCursor, w: visible ? colW : 0, h: 0 },
          attention: 0,
          floating: false,
        }
      }
    }
    xCursor += colW
  })

  for (const id of Object.keys(att)) {
    if (members.has(id)) continue
    const e = eff(id)
    if (e <= 0) continue
    const share = globalSum > 0 ? e / globalSum : 0
    const size = Math.min(1, share)
    out[id] = {
      rect: { x: (1 - size) / 2, y: (1 - size) / 2, w: size, h: size },
      attention: share,
      floating: true,
    }
  }

  return out
}
