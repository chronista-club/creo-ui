import type { JSX } from '@solidjs/web'
import { For, onCleanup } from 'solid-js'
import type { PaneRef, ResolvedMap, ResolvedPane } from '../types'

export interface FloatMovePosition {
  readonly x: number
  readonly y: number
}

export interface PaneStageProps {
  resolved: ResolvedMap
  /** Referentially stable pane list (`<For>` keys by reference; recreating objects remounts pane DOM and destroys terminal/input state). */
  panes: readonly PaneRef[]
  /** Invoked once per `PaneRef`; host stays mounted at 0 area when hidden/absent to preserve stateful DOM. */
  renderPane: (pane: PaneRef) => JSX.Element
  onFloatMove?: (id: string, pos: FloatMovePosition) => void
  class?: string
}

const ABSENT: ResolvedPane = {
  rect: { x: 0, y: 0, w: 0, h: 0 },
  attention: 0,
  floating: false,
}

/** Projects `ResolvedMap` onto positioned host elements without reparenting or unmounting panes. */
export function PaneStage(props: PaneStageProps): JSX.Element {
  let stageEl: HTMLDivElement | undefined

  // Clean up window pointer listeners if unmounted mid-drag.
  let activeDragCleanup: (() => void) | null = null
  onCleanup(() => activeDragCleanup?.())

  const startFloatDrag = (pane: PaneRef, ev: PointerEvent) => {
    const onFloatMove = props.onFloatMove
    const current = props.resolved[pane.id]
    if (!onFloatMove || !current?.floating || !stageEl) return
    ev.preventDefault()
    const stageRect = stageEl.getBoundingClientRect()
    if (stageRect.width <= 0 || stageRect.height <= 0) return
    const grabDX = (ev.clientX - stageRect.left) / stageRect.width - current.rect.x
    const grabDY = (ev.clientY - stageRect.top) / stageRect.height - current.rect.y

    const move = (e: PointerEvent) => {
      onFloatMove(pane.id, {
        x: (e.clientX - stageRect.left) / stageRect.width - grabDX,
        y: (e.clientY - stageRect.top) / stageRect.height - grabDY,
      })
    }
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
      activeDragCleanup = null
    }
    activeDragCleanup?.()
    activeDragCleanup = stop
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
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
      <For each={props.panes}>
        {(pane) => (
          <div
            data-pane-id={pane.id}
            data-floating={props.resolved[pane.id]?.floating ? 'true' : undefined}
            style={paneStyle(pane.id)}
            onPointerDown={(ev) => startFloatDrag(pane, ev)}
          >
            {props.renderPane(pane)}
          </div>
        )}
      </For>
    </div>
  )
}
