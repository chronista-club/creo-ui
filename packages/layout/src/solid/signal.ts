import type { Accessor } from 'solid-js'
import { createSignal, onCleanup } from 'solid-js'
import type { LayoutEngine } from '../engine'
import type { ResolvedMap } from '../types'

/** Subscribes to `scope`'s `ResolvedMap` as a Solid signal and unsubscribes on cleanup. */
export function useEngineResolved(engine: LayoutEngine, scope: string): Accessor<ResolvedMap> {
  const [resolved, setResolved] = createSignal<ResolvedMap>(engine.resolved(scope))
  const unsubscribe = engine.subscribe((s, r) => {
    if (s === scope) setResolved(r)
  })
  onCleanup(unsubscribe)
  return resolved
}
