import { type JSX, Portal } from '@solidjs/web'
import { createEffect, createSignal, For, Show } from 'solid-js'
import { componentSelector } from './component-id'
import { useEditorHover, useEditorMode, useEditorSelection } from './hooks'
import { useEditorHost } from './provider'
import type { SelectionInfo } from './types'

/** Consumer-owned section grouping registered `bind()` field IDs. */
export interface EditorSection {
  id: string
  label: string
  fieldIds: readonly string[]
  /** Human-readable write target scope. */
  scopeLabel: string
}

export interface EditorLayerProps {
  appName?: string
  sections?: readonly EditorSection[]
}

const SIBLING_OUTLINE_MAX = 80

const layerRootStyle = (visible: boolean): JSX.CSSProperties => ({
  position: 'fixed',
  inset: '0',
  'pointer-events': 'none',
  'z-index': '9998',
  visibility: visible ? 'visible' : 'hidden',
})

function Outline(props: { rect: DOMRect; kind: 'active' | 'sibling' | 'hover' }): JSX.Element {
  const border = (): string =>
    props.kind === 'active'
      ? 'var(--editor-mode-selection-outline-width, 2px) solid var(--editor-mode-selection-outline-active, #3b82f6)'
      : props.kind === 'hover'
        ? 'var(--editor-mode-selection-outline-width, 2px) solid var(--editor-mode-selection-outline-hover, #60a5fa)'
        : '1px dashed var(--editor-mode-selection-outline-hover, #60a5fa)'
  return (
    <div
      data-editor-outline={props.kind}
      style={{
        position: 'absolute',
        left: `${props.rect.left - 2}px`,
        top: `${props.rect.top - 2}px`,
        width: `${props.rect.width + 4}px`,
        height: `${props.rect.height + 4}px`,
        'pointer-events': 'none',
        border: border(),
        opacity: props.kind === 'sibling' ? '0.55' : '1',
        'border-radius': '6px',
        'box-sizing': 'border-box',
        transition: 'all 80ms ease',
      }}
    />
  )
}

function OutlineLabel(props: { rect: DOMRect; text: string }): JSX.Element {
  return (
    <div
      data-editor-outline-label
      style={{
        position: 'absolute',
        left: `${Math.max(2, props.rect.left - 2)}px`,
        top: `${Math.max(2, props.rect.top - 20)}px`,
        padding: '1px 6px',
        background: 'var(--editor-mode-selection-outline-active, #3b82f6)',
        color: 'var(--color-surface-bg, #fff)',
        'font-family': 'var(--typography-family-mono, monospace)',
        'font-size': '11px',
        'border-radius': '3px',
        'pointer-events': 'none',
        'white-space': 'nowrap',
      }}
    >
      {props.text}
    </div>
  )
}

/**
 * Headless Editor Mode viewport overlay: renders non-invasive selection, hover, and sibling
 * outlines while all adjustment controls live in the external `creo-inspector` window.
 */
export function EditorLayer(_props: EditorLayerProps = {}): JSX.Element {
  const host = useEditorHost()
  const mode = useEditorMode()
  const selection = useEditorSelection()
  const hover = useEditorHover()
  const [siblingRects, setSiblingRects] = createSignal<DOMRect[]>([])

  const syncRect = (): void => {
    const sel = host.selection()
    if (!sel?.element) return
    host.select({ ...sel, rect: sel.element.getBoundingClientRect() })
  }

  const syncSiblingsFor = (sel: SelectionInfo | null | undefined): void => {
    if (!sel?.componentId || typeof document === 'undefined') {
      setSiblingRects([])
      return
    }
    try {
      const all = document.querySelectorAll(componentSelector(sel.componentId))
      const rects: DOMRect[] = []
      for (const el of Array.from(all).slice(0, SIBLING_OUTLINE_MAX)) {
        if (el === sel.element) continue
        rects.push(el.getBoundingClientRect())
      }
      setSiblingRects(rects)
    } catch {
      setSiblingRects([])
    }
  }

  createEffect(
    () => selection(),
    (sel) => {
      syncSiblingsFor(sel)
    },
  )

  const syncAll = (): void => {
    syncRect()
    syncSiblingsFor(host.selection())
  }

  createEffect(
    () => mode(),
    (m) => {
      if (m !== 'on') return
      window.addEventListener('scroll', syncAll, true)
      window.addEventListener('resize', syncAll)
      return () => {
        window.removeEventListener('scroll', syncAll, true)
        window.removeEventListener('resize', syncAll)
      }
    },
  )

  return (
    <Portal>
      <div data-editor-layer style={layerRootStyle(mode() === 'on')}>
        <Show when={mode() === 'on'}>
          <For each={siblingRects()}>{(r) => <Outline rect={r} kind="sibling" />}</For>
          <Show when={selection()}>
            {(s) => (
              <>
                <Outline rect={s().rect} kind="active" />
                <OutlineLabel rect={s().rect} text={s().targetId} />
              </>
            )}
          </Show>
          <Show when={!selection() && hover()}>
            {(h) => (
              <>
                <Outline rect={h().rect} kind="hover" />
                <OutlineLabel rect={h().rect} text={h().targetId} />
              </>
            )}
          </Show>
        </Show>
      </div>
    </Portal>
  )
}
