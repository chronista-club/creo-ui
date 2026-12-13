import type { SettleAuthor, TransitionHandle } from './engine'

/** Maps elapsed seconds from `0` to `~1` at `settleTime` (overshoot is clamped to `[0, 1]` by scrub). */
export interface TimeCurve {
  position(elapsedSeconds: number): number
  settleTime: number
}

/** Critically damped spring curve (`~0.35s` settle, no overshoot). */
export const defaultCurve: TimeCurve = {
  position: (t) => 1 - Math.exp(-26.4 * t) * (1 + 26.4 * t),
  settleTime: 0.35,
}

export interface DriverRun {
  cancel(): void
  /** Resolves to `true` on completion, `false` if cancelled. */
  finished: Promise<boolean>
}

export interface TransitionDriver {
  start(apply: (t: number) => void, range?: { from?: number; to?: number }): DriverRun
}

export interface TimeDriverOptions {
  curve?: TimeCurve
  now?: () => number
  schedule?: (cb: () => void) => () => void
}

const defaultNow = (): number =>
  typeof performance !== 'undefined' ? performance.now() : Date.now()

// Guard requestAnimationFrame so non-browser/SSR environments fall back to setTimeout.
const defaultSchedule = (cb: () => void): (() => void) => {
  if (typeof requestAnimationFrame === 'function') {
    const id = requestAnimationFrame(() => cb())
    return () => cancelAnimationFrame(id)
  }
  const id = setTimeout(cb, 16)
  return () => clearTimeout(id)
}

const clamp01 = (n: number): number => Math.min(1, Math.max(0, n))

/** Samples `curve` over real time and lands exactly on `to` at `settleTime`. */
export function createTimeDriver(options: TimeDriverOptions = {}): TransitionDriver {
  const curve = options.curve ?? defaultCurve
  const now = options.now ?? defaultNow
  const schedule = options.schedule ?? defaultSchedule

  return {
    start(apply, range = {}) {
      const from = range.from ?? 0
      const to = range.to ?? 1
      let cancelled = false
      let cancelTick: (() => void) | null = null
      let resolveFinished!: (v: boolean) => void
      const finished = new Promise<boolean>((r) => {
        resolveFinished = r
      })
      const startAt = now()

      const step = (): void => {
        if (cancelled) return
        const elapsed = (now() - startAt) / 1000
        if (elapsed >= curve.settleTime) {
          apply(to)
          resolveFinished(true)
          return
        }
        const p = clamp01(curve.position(elapsed))
        apply(from + (to - from) * (Number.isFinite(p) ? p : 0))
        cancelTick = schedule(step)
      }
      // Schedule first tick asynchronously to avoid synchronous re-entrancy inside start().
      cancelTick = schedule(step)

      return {
        cancel() {
          if (cancelled) return
          cancelled = true
          cancelTick?.()
          resolveFinished(false)
        },
        finished,
      }
    },
  }
}

/** Immediately applies `to` synchronously (used for `prefers-reduced-motion`). */
export const jumpDriver: TransitionDriver = {
  start(apply, range = {}) {
    apply(range.to ?? 1)
    return { cancel() {}, finished: Promise.resolve(true) }
  },
}

/** Drives `handle` from its current `t` to `nearestEndpoint()`, then commits (`1`) or cancels (`0`). */
export function settleRelease(
  handle: TransitionHandle,
  driver: TransitionDriver,
  author: SettleAuthor = 'human',
): DriverRun {
  const to = handle.nearestEndpoint()
  const run = driver.start((t) => handle.scrub(t), { from: handle.t, to })
  run.finished.then((ok) => {
    if (!ok || handle.done) return
    if (to === 1) handle.commit(author)
    else handle.cancel()
  })
  return run
}
