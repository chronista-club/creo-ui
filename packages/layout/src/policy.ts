import type { DriverRun, TransitionDriver } from './drivers'
import { createTimeDriver } from './drivers'
import type { LayoutEngine, SettleAuthor, TransitionHandle } from './engine'
import type { Layout } from './types'

export type ApplyPolicy = 'off' | 'write' | 'read' | 'touch'

export interface ProposeOptions {
  policy: ApplyPolicy
  /** Driver for `read`/`touch` (defaults to `createTimeDriver()`; pass `jumpDriver` for reduced motion). */
  driver?: TransitionDriver
  /** Settle author recorded on commit (defaults to `'ai'`). */
  author?: SettleAuthor
}

export interface ProposeResult {
  accepted: boolean
  /** Active transition handle (omitted when `policy === 'off'`). */
  handle?: TransitionHandle
  /** Running driver for `read`/`touch`; cancel on human input to seize `touch`. */
  drive?: DriverRun
}

/** Applies a layout proposal under `off` (reject), `write` (open at `t=0`), or `read`/`touch` (drive to `1` and commit). */
export function proposeLayout(
  engine: LayoutEngine,
  scope: string,
  target: Layout,
  options: ProposeOptions,
): ProposeResult {
  if (options.policy === 'off') return { accepted: false }

  const handle = engine.beginTransition(scope, target)
  if (options.policy === 'write') return { accepted: true, handle }

  const driver = options.driver ?? createTimeDriver()
  const drive = driver.start((t) => handle.scrub(t))
  drive.finished.then((ok) => {
    if (ok && !handle.done) handle.commit(options.author ?? 'ai')
  })
  return { accepted: true, handle, drive }
}
