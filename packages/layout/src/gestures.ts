import { appendColumn, insertIntoColumn, isMember, memberIds, removePane } from './structure'
import type { Attention, Layout } from './types'

/** Returns all pane IDs (tiled and floating) with `attention > 0`. */
export function visibleIds(layout: Layout): string[] {
  return Object.keys(layout.attention).filter((id) => (layout.attention[id] ?? 0) > 0)
}

function withAttention(layout: Layout, attention: Attention): Layout {
  return { structure: layout.structure, attention, locks: layout.locks }
}

const MAX_SHARE = 0.99

/** Sets `id`'s normalized share while preserving relative ratios of untouched visible panes (`<= 0` delegates to `mute`). */
export function setShare(layout: Layout, id: string, share: number): Layout {
  if (share <= 0) return mute(layout, id)
  const s = Math.min(share, MAX_SHARE)
  const others = visibleIds(layout)
    .filter((v) => v !== id)
    .reduce((sum, v) => sum + (layout.attention[v] ?? 0), 0)
  if (others <= 0) {
    const prev = layout.attention[id] ?? 0
    if (prev > 0) return layout
    return withAttention(layout, { ...layout.attention, [id]: 1 })
  }
  const raw = (s / (1 - s)) * others
  return withAttention(layout, { ...layout.attention, [id]: raw })
}

/** Hides `id` (`attention = 0`); returns `layout` unchanged if `id` is already hidden or is the last visible pane. */
export function mute(layout: Layout, id: string): Layout {
  if ((layout.attention[id] ?? 0) <= 0) return layout
  const visible = visibleIds(layout)
  if (visible.length <= 1) return layout
  return withAttention(layout, { ...layout.attention, [id]: 0 })
}

/** Zeroes all panes except `id` (activating `id` at `1` if currently hidden). */
export function solo(layout: Layout, id: string): Layout {
  const prev = layout.attention[id] ?? 0
  const raw = prev > 0 ? prev : 1
  const attention: Record<string, number> = {}
  for (const key of Object.keys(layout.attention)) attention[key] = 0
  attention[id] = raw
  return withAttention(layout, attention)
}

/** Snaps target panes (defaults to all visible panes) to equal `1` weights. */
export function equalize(layout: Layout, ids?: readonly string[]): Layout {
  const targets = ids ?? visibleIds(layout)
  if (targets.length === 0) return layout
  const attention = { ...layout.attention } as Record<string, number>
  for (const id of targets) attention[id] = 1
  return withAttention(layout, attention)
}

export type DominanceDirection = 'left' | 'right' | 'up' | 'down'

/** Cyclically swaps the highest-attention tiled pane's weight in 2D (`left`/`right` across columns, `up`/`down` within column); no-op if dominant is floating. */
export function moveDominance(layout: Layout, dir: DominanceDirection): Layout {
  const att = layout.attention
  const members = memberIds(layout.structure)
  const memberSet = new Set(members)
  const visibleMembers = members.filter((id) => (att[id] ?? 0) > 0)
  const visibleFloats = Object.keys(att).filter((id) => !memberSet.has(id) && (att[id] ?? 0) > 0)
  const candidates = [...visibleMembers, ...visibleFloats]
  if (candidates.length === 0) return layout

  let dominant = candidates[0] as string
  for (const id of candidates) {
    if ((att[id] ?? 0) > (att[dominant] ?? 0)) dominant = id
  }
  if (!memberSet.has(dominant)) return layout

  const visibleColumns = layout.structure.columns
    .map((col) => col.panes.filter((p) => (att[p] ?? 0) > 0))
    .filter((panes) => panes.length > 0)
  const colIndex = visibleColumns.findIndex((panes) => panes.includes(dominant))
  if (colIndex < 0) return layout
  const column = visibleColumns[colIndex] as string[]

  let target: string
  if (dir === 'left' || dir === 'right') {
    const delta = dir === 'right' ? 1 : -1
    const nextCol = visibleColumns[
      (colIndex + delta + visibleColumns.length) % visibleColumns.length
    ] as string[]
    let best = nextCol[0] as string
    for (const p of nextCol) {
      if ((att[p] ?? 0) > (att[best] ?? 0)) best = p
    }
    target = best
  } else {
    const paneIndex = column.indexOf(dominant)
    const delta = dir === 'down' ? 1 : -1
    target = column[(paneIndex + delta + column.length) % column.length] as string
  }
  if (target === dominant) return layout

  return withAttention(layout, {
    ...att,
    [dominant]: att[target] ?? 0,
    [target]: att[dominant] ?? 0,
  })
}

export interface AdmitOptions {
  column?: number
  share?: number
}

/** Admits `id` into tiled structure (default: new trailing column at mean visible weight); no-op if already a member. */
export function admit(layout: Layout, id: string, opts: AdmitOptions = {}): Layout {
  if (isMember(layout.structure, id)) return layout
  const structure =
    opts.column != null
      ? insertIntoColumn(layout.structure, id, opts.column)
      : appendColumn(layout.structure, id)
  const visible = visibleIds(layout).filter((v) => v !== id)
  const mean =
    visible.length > 0
      ? visible.reduce((s, v) => s + (layout.attention[v] ?? 0), 0) / visible.length
      : 1
  const prev = layout.attention[id] ?? 0
  const raw = prev > 0 ? prev : mean
  const admitted: Layout = {
    structure,
    attention: { ...layout.attention, [id]: raw },
    locks: layout.locks,
  }
  return opts.share != null ? setShare(admitted, id, opts.share) : admitted
}

/** Moves `id` from tiled structure to floating while preserving its attention weight. */
export function popOut(layout: Layout, id: string): Layout {
  const structure = removePane(layout.structure, id)
  if (structure === layout.structure) return layout
  return { structure, attention: layout.attention, locks: layout.locks }
}

/** Docks a floating pane `id` into tiled structure while preserving its attention weight and reviving any dormant lock. */
export function popIn(layout: Layout, id: string, column?: number): Layout {
  if (isMember(layout.structure, id)) return layout
  const structure =
    column != null
      ? insertIntoColumn(layout.structure, id, column)
      : appendColumn(layout.structure, id)
  return { structure, attention: layout.attention, locks: layout.locks }
}

/** Locks the width share of `id`'s column (`<= 0` or non-finite delegates to `unlock`). */
export function lock(layout: Layout, id: string, share: number): Layout {
  if (!Number.isFinite(share) || share <= 0) return unlock(layout, id)
  const clamped = Math.min(share, MAX_SHARE)
  return {
    structure: layout.structure,
    attention: layout.attention,
    locks: { ...(layout.locks ?? {}), [id]: clamped },
  }
}

/** Removes `id`'s column width lock; returns `layout` unchanged if unlocked. */
export function unlock(layout: Layout, id: string): Layout {
  if (!layout.locks || !(id in layout.locks)) return layout
  const locks: Record<string, number> = { ...layout.locks }
  delete locks[id]
  return {
    structure: layout.structure,
    attention: layout.attention,
    locks: Object.keys(locks).length > 0 ? locks : undefined,
  }
}
