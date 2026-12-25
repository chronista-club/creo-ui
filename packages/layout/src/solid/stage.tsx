import type { JSX } from '@solidjs/web'
import { createEffect, createMemo, For, onCleanup } from 'solid-js'
import type { PaneRef, ResolvedMap, ResolvedPane } from '../types'

export interface FloatMovePosition {
  readonly x: number
  readonly y: number
}

export interface PaneStageProps {
  resolved: ResolvedMap
  /** Pane descriptors keyed by `pane.id`; host DOM stays mounted even when `panes` array or `PaneRef` objects are recreated. */
  panes: readonly PaneRef[]
  /** Invoked once per `pane.id`; host stays mounted at 0 area (`inert`) when hidden/absent to preserve stateful DOM. */
  renderPane: (pane: PaneRef) => JSX.Element
  onFloatMove?: (id: string, pos: FloatMovePosition) => void
  class?: string
}

const ABSENT: ResolvedPane = {
  rect: { x: 0, y: 0, w: 0, h: 0 },
  attention: 0,
  floating: false,
}

const INTERACTIVE_NO_DRAG_SELECTOR =
  'button, input, textarea, select, option, a[href], label, summary, [contenteditable=""], [contenteditable="true"], [data-pane-no-drag]'

function shouldStartFloatDrag(hostEl: HTMLElement, target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return true
  // Explicit drag handle inside the floating pane restricts drag initiation to that handle.
  if (hostEl.querySelector('[data-pane-drag-handle]')) {
    const inHandle = target.closest('[data-pane-drag-handle]')
    if (!inHandle || !hostEl.contains(inHandle)) return false
    const blocked = target.closest('[data-pane-no-drag]')
    return !(blocked && inHandle.contains(blocked))
  }
  const interactive = target.closest(INTERACTIVE_NO_DRAG_SELECTOR)
  return !(interactive && hostEl.contains(interactive))
}

function sameStringArray(a: readonly string[], b: readonly string[]): boolean {
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false
  }
  return true
}

/** Projects `ResolvedMap` onto positioned host elements without reparenting or unmounting panes. */
export function PaneStage(props: PaneStageProps): JSX.Element {
  let stageEl: HTMLDivElement | undefined
  const hostEls = new Map<string, HTMLDivElement>()

  // Clean up window pointer listeners if unmounted mid-drag.
  let activeDragCleanup: (() => void) | null = null
  onCleanup(() => activeDragCleanup?.())

  const panesById = createMemo(() => {
    const map = new Map<string, PaneRef>()
    for (const pane of props.panes) {
      if (!map.has(pane.id)) map.set(pane.id, pane)
    }
    return map
  })

  const paneIds = createMemo<readonly string[]>(() => Array.from(panesById().keys()), {
    equals: sameStringArray,
  })

  const isPaneVisible = (id: string): boolean => {
    const p = props.resolved[id] ?? ABSENT
    return p.rect.w > 0 && p.rect.h > 0
  }

  // Blur any focused element inside a pane that transitions to hidden/inert.
  createEffect(
    () => paneIds().filter((id) => !isPaneVisible(id)),
    (hiddenIds) => {
      for (const id of hiddenIds) {
        const host = hostEls.get(id)
        if (
          host &&
          typeof document !== 'undefined' &&
          document.activeElement instanceof HTMLElement &&
          host.contains(document.activeElement)
        ) {
          document.activeElement.blur()
        }
      }
    },
  )

  const startFloatDrag = (id: string, ev: PointerEvent) => {
    if (ev.button !== 0) return
    const onFloatMove = props.onFloatMove
    const current = props.resolved[id]
    const hostEl = hostEls.get(id)
    if (!onFloatMove || !current?.floating || !stageEl || !hostEl) return
    if (!shouldStartFloatDrag(hostEl, ev.target)) return
    ev.preventDefault()
    const stageRect = stageEl.getBoundingClientRect()
    if (stageRect.width <= 0 || stageRect.height <= 0) return
    const grabDX = (ev.clientX - stageRect.left) / stageRect.width - current.rect.x
    const grabDY = (ev.clientY - stageRect.top) / stageRect.height - current.rect.y

    const move = (e: PointerEvent) => {
      onFloatMove(id, {
        x: (e.clientX - stageRect.left) / stageRect.width - grabDX,
        y: (e.clientY - stageRect.top) / stageRect.height - grabDY,
      })
    }
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
      window.removeEventListener('pointercancel', stop)
      window.removeEventListener('blur', stop)
      activeDragCleanup = null
    }
    activeDragCleanup?.()
    activeDragCleanup = stop
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
    window.addEventListener('pointercancel', stop)
    window.addEventListener('blur', stop)
  }

  const paneStyle = (id: string): JSX.CSSProperties => {
    const p = props.resolved[id] ?? ABSENT
    const visible = p.rect.w > 0 && p.rect.h > 0
    return {
      position: 'absolute',
      left: `${p.rect.x * 100}%`,
      top: `${p.rect.y * 100}%`,
      width: `${p.rect.w * 100}%`,
      height: `${p.rect.h * 100}%`,
      opacity: visible ? 1 : 0,
      overflow: 'hidden',
      'z-index': p.floating ? String(100 + Math.round(p.attention * 100)) : 'auto',
      'pointer-events': visible ? 'auto' : 'none',
    }
  }

  return (
    <div
      ref={(el) => {
        stageEl = el
      }}
      class={props.class}
      style={{ position: 'relative', width: '100%', height: '100%' }}
    >
      <For each={paneIds()}>
        {(id) => {
          const paneProxy: PaneRef = {
            id,
            get kind() {
              return panesById().get(id)?.kind
            },
            get label() {
              return panesById().get(id)?.label
            },
          }
          onCleanup(() => {
            hostEls.delete(id)
          })
          return (
            <div
              ref={(el) => {
                hostEls.set(id, el)
              }}
              data-pane-id={id}
              data-floating={props.resolved[id]?.floating ? 'true' : undefined}
              inert={!isPaneVisible(id) ? true : undefined}
              style={paneStyle(id)}
              onPointerDown={(ev) => startFloatDrag(id, ev)}
            >
              {props.renderPane(paneProxy)}
            </div>
          )
        }}
      </For>
    </div>
  )
}
