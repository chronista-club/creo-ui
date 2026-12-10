import { interpolate } from './interpolate'
import { resolve } from './resolve'
import type { Layout, ResolvedMap, ResolvedPane, Scene } from './types'
import { EMPTY_LAYOUT } from './types'

export type SettleAuthor = 'human' | 'ai' | 'scene'

export interface SettleEntry {
  readonly layout: Layout
  readonly at: number
  readonly author: SettleAuthor
}

export interface FloatPosition {
  readonly x: number
  readonly y: number
}

export type ResolvedListener = (scope: string, resolved: ResolvedMap) => void

/** Handle for an in-flight transition from a frozen `ResolvedMap` snapshot to `target`; becomes a no-op once committed, cancelled, or seized. */
export interface TransitionHandle {
  readonly scope: string
  readonly t: number
  readonly done: boolean
  readonly target: Layout
  /** Scrubs `t` in `[0, 1]` (non-finite values jump to `1`). */
  scrub(t: number): void
  /** Mutates `target` while keeping the active morph running. */
  updateTarget(fn: (layout: Layout) => Layout): void
  /** Commits `target` as current layout and records a settle entry. */
  commit(author: SettleAuthor): void
  /** Cancels the transition without modifying `current` or `history`. */
  cancel(): void
  /** Returns `0` when `t < 0.5`, else `1`. */
  nearestEndpoint(): 0 | 1
}

export interface LayoutEngineOptions {
  clock?: () => number
  taper?: (raw: number) => number
}

export interface LayoutEngine {
  current(scope: string): Layout
  /** Applies a layout update without recording a settle entry (seizes any active transition). */
  update(scope: string, fn: (layout: Layout) => Layout): void
  /** Clones and applies `scene.layout` and settles with `author = 'scene'`. */
  applyScene(scope: string, scene: Scene): void
  /** Records the current layout in `scope`'s settle log. */
  settle(scope: string, author: SettleAuthor): void
  history(scope: string): readonly SettleEntry[]
  /** Restores the most recent settled layout; returns `false` if history is empty. */
  restoreLastSettle(scope: string): boolean
  /** Moves a floating pane ephemerally within `[0, 1]` without recording history. */
  moveFloat(scope: string, id: string, pos: FloatPosition): void
  /** Opens a transition at `t = 0` from the currently projected `ResolvedMap` to `target` (chains smoothly if already transitioning). */
  beginTransition(scope: string, target: Layout): TransitionHandle
  transition(scope: string): TransitionHandle | null
  resolved(scope: string): ResolvedMap
  subscribe(listener: ResolvedListener): () => void
}

interface ActiveTransition {
  base: ResolvedMap
  target: Layout
  targetResolved: ResolvedMap
  t: number
}

interface ScopeState {
  layout: Layout
  log: SettleEntry[]
  floatPos: Map<string, FloatPosition>
  transition: ActiveTransition | null
  transitionHandle: TransitionHandle | null
}

const clamp01 = (n: number): number => Math.min(1, Math.max(0, n))

/** Deep-clones pure `Layout` data without relying on DOM `structuredClone`. */
export const cloneLayout = (layout: Layout): Layout => ({
  structure: { columns: layout.structure.columns.map((col) => ({ panes: [...col.panes] })) },
  attention: { ...layout.attention },
  locks: layout.locks ? { ...layout.locks } : undefined,
})

export function createLayoutEngine(options: LayoutEngineOptions = {}): LayoutEngine {
  const clock = options.clock ?? (() => Date.now())
  const taper = options.taper
  const scopes = new Map<string, ScopeState>()
  const listeners = new Set<ResolvedListener>()

  const state = (scope: string): ScopeState => {
    let s = scopes.get(scope)
    if (!s) {
      s = {
        layout: EMPTY_LAYOUT,
        log: [],
        floatPos: new Map(),
        transition: null,
        transitionHandle: null,
      }
      scopes.set(scope, s)
    }
    return s
  }

  // Skip pruning when projecting a transition target so intermediate states don't drop ephemeral float positions.
  const overlayFloats = (s: ScopeState, base: ResolvedMap, prune: boolean): ResolvedMap => {
    if (prune) {
      for (const id of [...s.floatPos.keys()]) {
        if (!base[id]?.floating) s.floatPos.delete(id)
      }
    }
    if (s.floatPos.size === 0) return base
    const out: Record<string, ResolvedPane> = { ...base }
    for (const [id, pos] of s.floatPos) {
      const pane = out[id]
      if (!pane?.floating) continue
      out[id] = {
        ...pane,
        rect: {
          ...pane.rect,
          x: clamp01(Math.min(pos.x, 1 - pane.rect.w)),
          y: clamp01(Math.min(pos.y, 1 - pane.rect.h)),
        },
      }
    }
    return out
  }

  const project = (s: ScopeState): ResolvedMap => {
    if (s.transition) {
      return interpolate(s.transition.base, s.transition.targetResolved, s.transition.t)
    }
    return overlayFloats(s, resolve(s.layout, { taper }), true)
  }

  const seize = (s: ScopeState): void => {
    s.transition = null
  }

  const notify = (scope: string): void => {
    const projected = project(state(scope))
    for (const listener of listeners) listener(scope, projected)
  }

  return {
    current(scope) {
      return state(scope).layout
    },
    update(scope, fn) {
      const s = state(scope)
      seize(s)
      s.layout = fn(s.layout)
      notify(scope)
    },
    applyScene(scope, scene) {
      const s = state(scope)
      seize(s)
      s.layout = cloneLayout(scene.layout)
      s.log.push({ layout: cloneLayout(s.layout), at: clock(), author: 'scene' })
      notify(scope)
    },
    settle(scope, author) {
      const s = state(scope)
      s.log.push({ layout: cloneLayout(s.layout), at: clock(), author })
    },
    history(scope) {
      return [...state(scope).log]
    },
    restoreLastSettle(scope) {
      const s = state(scope)
      const last = s.log[s.log.length - 1]
      if (!last) return false
      seize(s)
      s.layout = cloneLayout(last.layout)
      notify(scope)
      return true
    },
    moveFloat(scope, id, pos) {
      const s = state(scope)
      seize(s)
      s.floatPos.set(id, { x: clamp01(pos.x), y: clamp01(pos.y) })
      notify(scope)
    },
    beginTransition(scope, target) {
      const s = state(scope)
      const tr: ActiveTransition = {
        base: project(s),
        target: cloneLayout(target),
        targetResolved: {},
        t: 0,
      }
      tr.targetResolved = overlayFloats(s, resolve(tr.target, { taper }), false)
      s.transition = tr

      const live = (): boolean => s.transition === tr
      const handle: TransitionHandle = {
        scope,
        get t() {
          return tr.t
        },
        get done() {
          return !live()
        },
        get target() {
          return tr.target
        },
        scrub(t) {
          if (!live()) return
          tr.t = Number.isFinite(t) ? clamp01(t) : 1
          notify(scope)
        },
        updateTarget(fn) {
          if (!live()) return
          tr.target = fn(tr.target)
          tr.targetResolved = overlayFloats(s, resolve(tr.target, { taper }), false)
          notify(scope)
        },
        commit(author) {
          if (!live()) return
          s.transition = null
          s.layout = cloneLayout(tr.target)
          s.log.push({ layout: cloneLayout(s.layout), at: clock(), author })
          notify(scope)
        },
        cancel() {
          if (!live()) return
          s.transition = null
          notify(scope)
        },
        nearestEndpoint() {
          return tr.t >= 0.5 ? 1 : 0
        },
      }
      s.transitionHandle = handle
      notify(scope)
      return handle
    },
    transition(scope) {
      const s = state(scope)
      return s.transition ? s.transitionHandle : null
    },
    resolved(scope) {
      return project(state(scope))
    },
    subscribe(listener) {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
  }
}
