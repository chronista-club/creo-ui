import type { Layout } from './types'

export function lcg(seed: number): () => number {
  let s = seed >>> 0
  return () => {
    s = (s * 1664525 + 1013904223) >>> 0
    return s / 2 ** 32
  }
}

export interface RandomLayoutOptions {
  maxColumns?: number
  maxPanesPerColumn?: number
  maxFloats?: number
  hiddenRatio?: number
  lockRatio?: number
}

export function randomLayout(rand: () => number, opts: RandomLayoutOptions = {}): Layout {
  const maxColumns = opts.maxColumns ?? 4
  const maxPanes = opts.maxPanesPerColumn ?? 3
  const maxFloats = opts.maxFloats ?? 2
  const hiddenRatio = opts.hiddenRatio ?? 0.25

  const columns: { panes: string[] }[] = []
  const attention: Record<string, number> = {}
  let serial = 0

  const nColumns = 1 + Math.floor(rand() * maxColumns)
  for (let c = 0; c < nColumns; c++) {
    const nPanes = 1 + Math.floor(rand() * maxPanes)
    const panes: string[] = []
    for (let p = 0; p < nPanes; p++) {
      const id = `p${serial++}`
      panes.push(id)
      attention[id] = rand() < hiddenRatio ? 0 : 0.05 + rand() * 0.95
    }
    columns.push({ panes })
  }

  const nFloats = Math.floor(rand() * (maxFloats + 1))
  for (let f = 0; f < nFloats; f++) {
    attention[`f${f}`] = 0.05 + rand() * 0.95
  }

  const lockRatio = opts.lockRatio ?? 0.3
  const members = columns.flatMap((c) => c.panes)
  if (members.length > 0 && rand() < lockRatio) {
    const locks: Record<string, number> = {}
    const n = 1 + Math.floor(rand() * 2)
    for (let i = 0; i < n; i++) {
      const target = members[Math.floor(rand() * members.length)] as string
      locks[target] = 0.1 + rand() * 0.8
    }
    return { structure: { columns }, attention, locks }
  }

  return { structure: { columns }, attention }
}
