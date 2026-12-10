import { type JSX, Portal } from '@solidjs/web'
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from 'solid-js'
import { AppEditorPanel, type EditorLayerProps } from './app-panel'
import { readClassDeclarations } from './class-overrides'
import { componentDisplayName, componentIdOfElement, componentSelector } from './component-id'
import type { ComponentTreeNode } from './component-tree'
import { FieldEditor } from './fields'
import { useEditorHover, useEditorMode, useEditorSelection } from './hooks'
import { messages, useT } from './i18n'
import { useClassOverrides, useComponentResolver, useEditorHost } from './provider'
import type { EditorField, SelectionInfo } from './types'

const layerRootStyle = (visible: boolean): JSX.CSSProperties => ({
  position: 'fixed',
  inset: '0',
  'pointer-events': 'none',
  'z-index': '9998',
  visibility: visible ? 'visible' : 'hidden',
})

const panelBaseStyle: JSX.CSSProperties = {
  position: 'fixed',
  width: 'min(var(--editor-mode-dock-width, 360px), calc(100vw - 24px))',
  'box-sizing': 'border-box',
  'max-height': 'calc(100dvh - var(--editor-mode-dock-top, 0px) - 24px)',
  'overflow-y': 'auto',
  display: 'flex',
  'flex-direction': 'column',
  gap: '10px',
  padding: '14px',
  background: 'var(--color-surface-surface)',
  border: '1px solid var(--editor-mode-region-border)',
  'border-radius': '12px',
  'box-shadow': '0 12px 40px oklch(0 0 0 / 0.35)',
  'pointer-events': 'auto',
  'z-index': '9999',
  'font-family': 'var(--typography-family-sans)',
}

const dragHandleStyle = (dragging: boolean): JSX.CSSProperties => ({
  display: 'flex',
  'align-items': 'center',
  gap: '6px',
  'font-size': '15px',
  'font-weight': '700',
  color: 'var(--color-text-primary)',
  cursor: dragging ? 'grabbing' : 'grab',
  'touch-action': 'none',
  'user-select': 'none',
})

const gripStyle: JSX.CSSProperties = {
  'margin-left': 'auto',
  'font-size': '12px',
  'letter-spacing': '-1px',
  color: 'var(--color-text-tertiary)',
}

const panelHeaderStyle: JSX.CSSProperties = {
  display: 'flex',
  'flex-direction': 'column',
  gap: '4px',
  'padding-bottom': '8px',
  'border-bottom': '1px solid var(--editor-mode-region-border)',
}

const panelHintStyle: JSX.CSSProperties = {
  'font-size': '10px',
  color: 'var(--color-text-tertiary)',
  display: 'flex',
  'align-items': 'center',
  gap: '5px',
  'flex-wrap': 'wrap',
}

const kbdInlineStyle: JSX.CSSProperties = {
  display: 'inline-block',
  padding: '1px 5px',
  'font-family': 'var(--typography-family-sans)',
  'font-size': '10px',
  background: 'var(--color-surface-bg-subtle)',
  border: '1px solid var(--editor-mode-region-border)',
  'border-radius': '3px',
}

const dotStyle = (accent: string): JSX.CSSProperties => ({
  width: '6px',
  height: '6px',
  'border-radius': '999px',
  background: accent,
  'flex-shrink': '0',
})

const sectionStyle: JSX.CSSProperties = {
  display: 'flex',
  'flex-direction': 'column',
  gap: '6px',
}

const _sectionTitleStyle: JSX.CSSProperties = {
  display: 'flex',
  'align-items': 'center',
  gap: '6px',
  'font-size': '11px',
  'font-weight': '700',
  'letter-spacing': '0.08em',
  'text-transform': 'uppercase',
  color: 'var(--color-brand-primary)',
}

const listStyle: JSX.CSSProperties = {
  display: 'flex',
  'flex-direction': 'column',
  gap: '1px',
  margin: '0',
  padding: '0',
  'list-style': 'none',
}

const rowStyle = (depth: number): JSX.CSSProperties => ({
  display: 'flex',
  'align-items': 'center',
  gap: '2px',
  'padding-left': `${depth * 12}px`,
})

const twistyStyle: JSX.CSSProperties = {
  width: '14px',
  padding: '0',
  background: 'none',
  border: 'none',
  'font-size': '11px',
  color: 'var(--color-text-tertiary)',
  cursor: 'pointer',
  'flex-shrink': '0',
}

const rowLabelStyle: JSX.CSSProperties = {
  display: 'flex',
  'align-items': 'center',
  gap: '6px',
  flex: '1',
  'min-width': '0',
  padding: '3px 6px',
  background: 'transparent',
  border: 'none',
  'border-radius': '4px',
  'font-family': 'var(--typography-family-mono, monospace)',
  'font-size': '12px',
  'text-align': 'left',
  color: 'var(--color-text-primary)',
  cursor: 'pointer',
}

const countBadgeStyle: JSX.CSSProperties = {
  'font-size': '11px',
  color: 'var(--color-text-tertiary)',
}

const knobCountStyle: JSX.CSSProperties = {
  'margin-left': 'auto',
  'font-size': '11px',
  color: 'var(--color-text-tertiary)',
  'font-variant-numeric': 'tabular-nums',
}

const emptyHintStyle: JSX.CSSProperties = {
  'font-size': '12px',
  color: 'var(--color-text-tertiary)',
  'font-style': 'italic',
  margin: '0',
}

const backButtonStyle: JSX.CSSProperties = {
  display: 'inline-flex',
  'align-items': 'center',
  gap: '4px',
  padding: '2px 8px',
  background: 'transparent',
  border: '1px solid var(--editor-mode-region-border)',
  'border-radius': '4px',
  'font-size': '11px',
  color: 'var(--color-text-secondary)',
  cursor: 'pointer',
  'flex-shrink': '0',
}

const detailTitleStyle: JSX.CSSProperties = {
  'font-family': 'var(--typography-family-mono, monospace)',
  'font-size': '12px',
  'font-weight': '700',
  color: 'var(--color-brand-primary)',
  'white-space': 'nowrap',
  overflow: 'hidden',
  'text-overflow': 'ellipsis',
}

const breadcrumbRowStyle: JSX.CSSProperties = {
  display: 'flex',
  'flex-wrap': 'wrap',
  gap: '4px',
}

const breadcrumbItemStyle: JSX.CSSProperties = {
  padding: '1px 6px',
  background: 'transparent',
  border: '1px solid var(--editor-mode-region-border)',
  'border-radius': '999px',
  'font-family': 'var(--typography-family-mono, monospace)',
  'font-size': '11px',
  color: 'var(--color-text-secondary)',
  cursor: 'pointer',
}

const propRowStyle: JSX.CSSProperties = {
  display: 'grid',
  'grid-template-columns': '1fr 1.2fr auto',
  'align-items': 'center',
  gap: '6px',
}

const propNameStyle = (edited: boolean): JSX.CSSProperties => ({
  'font-family': 'var(--typography-family-mono, monospace)',
  'font-size': '11px',
  color: edited ? 'var(--color-brand-primary)' : 'var(--color-text-secondary)',
  'white-space': 'nowrap',
  overflow: 'hidden',
  'text-overflow': 'ellipsis',
})

const propInputStyle = (edited: boolean): JSX.CSSProperties => ({
  width: '100%',
  padding: '2px 6px',
  background: 'var(--color-surface-bg-subtle)',
  border: `1px solid ${edited ? 'var(--color-brand-primary)' : 'var(--editor-mode-region-border)'}`,
  'border-radius': '4px',
  'font-family': 'var(--typography-family-mono, monospace)',
  'font-size': '11px',
  color: 'var(--color-text-primary)',
})

const propResetStyle: JSX.CSSProperties = {
  padding: '1px 5px',
  background: 'transparent',
  border: '1px solid var(--editor-mode-region-border)',
  'border-radius': '4px',
  'font-size': '9px',
  color: 'var(--color-text-tertiary)',
  cursor: 'pointer',
  'flex-shrink': '0',
}

const hatchHintStyle: JSX.CSSProperties = {
  margin: '0',
  'font-size': '9px',
  color: 'var(--color-text-tertiary)',
}

function OtherPropsSection(props: { componentId: string }): JSX.Element {
  const overrides = useClassOverrides()
  const t = useT()
  const [copied, setCopied] = createSignal(false)

  const declarations = createMemo(() => readClassDeclarations(props.componentId))
  const componentOverrides = (): Record<string, string> =>
    overrides?.overrides()[props.componentId] ?? {}

  const rows = (): { property: string; base: string | null }[] => {
    const base = declarations()
    const known = new Set(base.map((d) => d.property))
    const added = Object.keys(componentOverrides()).filter((p) => !known.has(p))
    return [
      ...base.map((d) => ({ property: d.property, base: d.value })),
      ...added.map((p) => ({ property: p, base: null })),
    ]
  }

  const currentValue = (property: string, base: string | null): string =>
    componentOverrides()[property] ?? base ?? ''

  const onAdd = (raw: string): void => {
    const i = raw.indexOf(':')
    if (i <= 0 || !overrides) return
    const property = raw.slice(0, i).trim()
    const value = raw.slice(i + 1).trim()
    if (property && value) overrides.set(props.componentId, property, value)
  }

  const copyCss = (): void => {
    const css = overrides?.cssFor(props.componentId)
    if (!css || typeof navigator === 'undefined') return
    navigator.clipboard?.writeText(css).then(() => {
      setCopied(true)
      setTimeout(() => setCopied(false), 1500)
    })
  }

  return (
    <GlobalGroup title={t(messages.discovery.otherProps)}>
      <p style={hatchHintStyle}>{t(messages.discovery.otherPropsHint)}</p>
      <For each={rows()}>
        {(row) => {
          const edited = (): boolean => row.property in componentOverrides()
          return (
            <div style={propRowStyle}>
              <span style={propNameStyle(edited())} title={row.property}>
                {row.property}
              </span>
              <input
                type="text"
                style={propInputStyle(edited())}
                value={currentValue(row.property, row.base)}
                onInput={(e) =>
                  overrides?.set(props.componentId, row.property, e.currentTarget.value)
                }
              />
              <Show when={edited()} fallback={<span style={{ width: '30px' }} />}>
                <button
                  type="button"
                  style={propResetStyle}
                  onClick={() => overrides?.remove(props.componentId, row.property)}
                >
                  {t(messages.discovery.reset)}
                </button>
              </Show>
            </div>
          )
        }}
      </For>
      <input
        type="text"
        style={propInputStyle(false)}
        placeholder={t(messages.discovery.addProperty)}
        onKeyDown={(e) => {
          if (e.key === 'Enter') {
            onAdd(e.currentTarget.value)
            e.currentTarget.value = ''
          }
        }}
      />
      <Show when={Object.keys(componentOverrides()).length > 0}>
        <button type="button" style={propResetStyle} onClick={copyCss}>
          {copied() ? t(messages.discovery.copied) : t(messages.discovery.copyCss)}
        </button>
      </Show>
    </GlobalGroup>
  )
}

const groupToggleStyle: JSX.CSSProperties = {
  display: 'flex',
  'align-items': 'center',
  gap: '4px',
  padding: '0',
  background: 'none',
  border: 'none',
  'font-size': '11px',
  'font-weight': '700',
  'letter-spacing': '0.08em',
  'text-transform': 'uppercase',
  'text-align': 'left',
  color: 'var(--color-text-tertiary)',
  cursor: 'pointer',
}

function GlobalGroup(props: {
  title: string
  defaultOpen?: boolean
  accent?: string
  count?: number
  open?: boolean
  onToggle?: (open: boolean) => void
  children: JSX.Element
}): JSX.Element {
  const [localOpen, setLocalOpen] = createSignal(props.defaultOpen ?? false)
  const open = (): boolean => (props.onToggle ? (props.open ?? false) : localOpen())
  const toggle = (): void => {
    const next = !open()
    if (props.onToggle) props.onToggle(next)
    else setLocalOpen(next)
  }
  return (
    <div>
      <button
        type="button"
        style={{
          ...groupToggleStyle,
          width: '100%',
          ...(props.accent ? { color: props.accent } : {}),
        }}
        aria-expanded={open() ? 'true' : 'false'}
        onClick={toggle}
      >
        <span>{open() ? '▾' : '▸'}</span>
        {props.title}
        <Show when={props.count !== undefined}>
          <span
            style={{
              'margin-left': 'auto',
              'font-weight': '400',
              color: 'var(--color-text-tertiary)',
            }}
          >
            {props.count}
          </span>
        </Show>
      </button>
      <Show when={open()}>
        <div
          style={{ display: 'flex', 'flex-direction': 'column', gap: '6px', 'margin-top': '6px' }}
        >
          {props.children}
        </div>
      </Show>
    </div>
  )
}

function TreeRow(props: {
  node: ComponentTreeNode
  depth: number
  onPick: (node: ComponentTreeNode) => void
  onHover: (node: ComponentTreeNode | null) => void
  pickHint: string
}): JSX.Element {
  const [open, setOpen] = createSignal(true)
  return (
    <li>
      <div style={rowStyle(props.depth)}>
        <Show
          when={props.node.children.length > 0}
          fallback={<span style={{ width: '14px', 'flex-shrink': '0' }} />}
        >
          <button
            type="button"
            style={twistyStyle}
            onClick={() => setOpen(!open())}
            aria-label={open() ? 'collapse' : 'expand'}
          >
            {open() ? '▾' : '▸'}
          </button>
        </Show>
        <button
          type="button"
          style={rowLabelStyle}
          onClick={() => props.onPick(props.node)}
          onMouseEnter={() => props.onHover(props.node)}
          onFocus={() => props.onHover(props.node)}
          title={props.pickHint}
        >
          {props.node.label}
          <Show when={props.node.count > 1}>
            <span style={countBadgeStyle}>×{props.node.count}</span>
          </Show>
          <Show when={props.node.knobCount > 0}>
            <span style={knobCountStyle}>{props.node.knobCount}</span>
          </Show>
        </button>
      </div>
      <Show when={open() && props.node.children.length > 0}>
        <ul style={listStyle}>
          <For each={props.node.children}>
            {(child) => (
              <TreeRow
                node={child}
                depth={props.depth + 1}
                onPick={props.onPick}
                onHover={props.onHover}
                pickHint={props.pickHint}
              />
            )}
          </For>
        </ul>
      </Show>
    </li>
  )
}

function Outline(props: { rect: DOMRect; kind: 'active' | 'sibling' | 'hover' }): JSX.Element {
  const border = (): string =>
    props.kind === 'active'
      ? 'var(--editor-mode-selection-outline-width) solid var(--editor-mode-selection-outline-active)'
      : props.kind === 'hover'
        ? 'var(--editor-mode-selection-outline-width) solid var(--editor-mode-selection-outline-hover)'
        : '1px dashed var(--editor-mode-selection-outline-hover)'
  return (
    <div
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
      style={{
        position: 'absolute',
        left: `${Math.max(2, props.rect.left - 2)}px`,
        top: `${Math.max(2, props.rect.top - 20)}px`,
        padding: '1px 6px',
        background: 'var(--editor-mode-selection-outline-active)',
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

function ancestorComponents(el: Element): { componentId: string; element: Element }[] {
  const out: { componentId: string; element: Element }[] = []
  let cur = el.parentElement
  while (cur) {
    const componentId = componentIdOfElement(cur)
    if (componentId) out.push({ componentId, element: cur })
    cur = cur.parentElement
  }
  return out
}

const SIBLING_OUTLINE_MAX = 80

/** Editor Mode UI layer: floating panel, DOM component discovery, and selection outlines. */
export function EditorLayer(props: EditorLayerProps = {}): JSX.Element {
  const host = useEditorHost()
  const mode = useEditorMode()
  const selection = useEditorSelection()
  const hover = useEditorHover()
  const resolver = useComponentResolver()
  const t = useT()

  const [tree, setTree] = createSignal<ComponentTreeNode[]>([])
  const refresh = (): void => {
    setTree(resolver ? resolver.tree() : [])
  }

  // selection 往復で子 group が再 mount されても開閉を維持するため panel 側で保持
  const [openGroups, setOpenGroups] = createSignal<Record<string, boolean>>({})
  const groupOpen = (key: string): boolean => !!openGroups()[key]
  const toggleGroup = (key: string, open: boolean): void => {
    setOpenGroups((prev) => ({ ...prev, [key]: open }))
  }
  createEffect(
    () => mode(),
    (m) => {
      if (m === 'on') setOpenGroups({})
    },
  )

  createEffect(
    () => [mode(), selection()] as const,
    ([m, sel]) => {
      if (m === 'on' && !sel) refresh()
    },
  )

  const syncRect = (): void => {
    const sel = host.selection()
    if (!sel?.element) return
    host.select({ ...sel, rect: sel.element.getBoundingClientRect() })
  }

  const selectElement = (element: Element, componentId: string): void => {
    if (!resolver) return
    const fieldIds = resolver.register(resolver.match(element), element)
    host.select({
      targetId: componentDisplayName(componentId),
      componentId,
      fieldIds,
      element,
      rect: element.getBoundingClientRect(),
    })
    element.scrollIntoView({ block: 'center', behavior: 'smooth' })
  }

  const pick = (node: ComponentTreeNode): void => {
    selectElement(node.element, node.componentId)
  }

  const hoverNode = (node: ComponentTreeNode | null): void => {
    if (!node) {
      host.setHover(null)
      return
    }
    host.setHover({
      targetId: node.label,
      fieldIds: [],
      componentId: node.componentId,
      element: node.element,
      rect: node.element.getBoundingClientRect(),
    })
  }

  const [siblingRects, setSiblingRects] = createSignal<DOMRect[]>([])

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

  const syncSiblings = (): void => {
    syncSiblingsFor(host.selection())
  }

  createEffect(
    () => selection(),
    (sel) => {
      syncSiblingsFor(sel)
    },
  )

  const detailFields = (): EditorField[] => {
    const sel = selection()
    if (!sel) return []
    const idSet = new Set(sel.fieldIds)
    return host
      .fields()
      .filter((f: EditorField) => idSet.has(f.id))
      .sort((a: EditorField, b: EditorField) => (a.order ?? 0) - (b.order ?? 0))
  }

  const ancestors = (): { componentId: string; element: Element }[] => {
    const el = selection()?.element
    return el ? ancestorComponents(el) : []
  }

  const back = (): void => {
    host.clearSelection()
  }

  const syncAll = (): void => {
    syncRect()
    syncSiblings()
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

  let panelRef: HTMLDivElement | undefined
  const posKey = `${host.namespace}:layer:panel-pos`
  const readSavedPos = (): { x: number; y: number } | null => {
    if (typeof localStorage === 'undefined') return null
    try {
      const raw = localStorage.getItem(posKey)
      if (!raw) return null
      const p = JSON.parse(raw)
      return typeof p?.x === 'number' && typeof p?.y === 'number' ? { x: p.x, y: p.y } : null
    } catch {
      return null
    }
  }
  const [pos, setPos] = createSignal<{ x: number; y: number } | null>(readSavedPos())
  const [dragging, setDragging] = createSignal(false)

  const savePos = (p: { x: number; y: number }): void => {
    if (typeof localStorage === 'undefined') return
    try {
      localStorage.setItem(posKey, JSON.stringify(p))
    } catch {
      // ignore
    }
  }

  const clampToViewport = (): void => {
    const p = pos()
    if (!p || !panelRef) return
    const maxX = Math.max(0, window.innerWidth - panelRef.offsetWidth)
    const maxY = Math.max(0, window.innerHeight - panelRef.offsetHeight)
    const x = Math.min(Math.max(0, p.x), maxX)
    const y = Math.min(Math.max(0, p.y), maxY)
    if (x !== p.x || y !== p.y) {
      setPos({ x, y })
      savePos({ x, y })
    }
  }

  // pointerup 前の unmount (Esc → Show 破棄等) で window listener を leak させない
  let stopDrag: (() => void) | null = null

  const onHandleDown = (e: PointerEvent): void => {
    if (!panelRef || e.button !== 0) return
    e.preventDefault()
    const rect = panelRef.getBoundingClientRect()
    const offX = e.clientX - rect.left
    const offY = e.clientY - rect.top
    setDragging(true)
    const clamp = (v: number, max: number): number => Math.min(Math.max(0, v), Math.max(0, max))
    const move = (ev: PointerEvent): void => {
      const w = panelRef?.offsetWidth ?? 0
      const h = panelRef?.offsetHeight ?? 0
      setPos({
        x: clamp(ev.clientX - offX, window.innerWidth - w),
        y: clamp(ev.clientY - offY, window.innerHeight - h),
      })
    }
    const up = (): void => {
      setDragging(false)
      const p = pos()
      if (p) savePos(p)
      stopDrag?.()
    }
    stopDrag = (): void => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', up)
      stopDrag = null
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', up)
  }

  onCleanup(() => stopDrag?.())

  const panelPosStyle = (): JSX.CSSProperties => {
    const p = pos()
    return p
      ? { left: `${p.x}px`, top: `${p.y}px` }
      : { top: 'var(--editor-mode-dock-top, 12px)', right: '12px' }
  }

  // Portal で祖先の perspective 等による containing block を避け、position:fixed を viewport 基準に保つ
  return (
    <Portal>
      <div data-editor-layer style={layerRootStyle(mode() === 'on')}>
        <Show when={mode() === 'on'}>
          {/* 同 class の他 instance (淡)。「ノブを回すとここも変わる」の可視化 */}
          <For each={siblingRects()}>{(r) => <Outline rect={r} kind="sibling" />}</For>
          {/* 選択アンカー (強) + class 名ラベル */}
          <Show when={selection()}>
            {(s) => (
              <>
                <Outline rect={s().rect} kind="active" />
                <OutlineLabel rect={s().rect} text={s().targetId} />
              </>
            )}
          </Show>
          {/* hover プレビュー (選択前のみ)。何が選ばれるかを click 前に見せる */}
          <Show when={!selection() && hover()}>
            {(h) => (
              <>
                <Outline rect={h().rect} kind="hover" />
                <OutlineLabel rect={h().rect} text={h().targetId} />
              </>
            )}
          </Show>

          <div
            ref={(el) => {
              panelRef = el
              if (typeof queueMicrotask !== 'undefined') queueMicrotask(clampToViewport)
            }}
            style={{ ...panelBaseStyle, ...panelPosStyle() }}
            data-editor-panel
          >
            <header style={panelHeaderStyle}>
              <div style={dragHandleStyle(dragging())} onPointerDown={onHandleDown}>
                <span style={dotStyle('var(--editor-mode-axis-future)')} />
                {props.appName ?? t({ ja: 'このアプリ', en: 'This app' })} · Editor
                <span style={gripStyle} aria-hidden="true">
                  ⠿
                </span>
              </div>
              <button type="button" style={backButtonStyle} onClick={() => host.disable()}>
                {t({ ja: '閉じる', en: 'Close' })}
              </button>
              <div style={panelHintStyle}>
                <kbd style={kbdInlineStyle}>Esc</kbd>{' '}
                {selection()
                  ? t(messages.editorMode.escapeToDeselect)
                  : t(messages.editorMode.escapeToExit)}{' '}
                · <kbd style={kbdInlineStyle}>Ctrl+Shift+E</kbd>{' '}
                {t(messages.editorMode.toggleShortcut)}
              </div>
            </header>

            <AppEditorPanel {...props} onBrowse={refresh}>
              <Show
                when={selection()}
                fallback={
                  <section style={sectionStyle}>
                    <GlobalGroup
                      title={t(messages.discovery.title)}
                      accent="var(--color-brand-primary)"
                      count={tree().length}
                      open={groupOpen('discovery')}
                      onToggle={(o) => toggleGroup('discovery', o)}
                    >
                      <Show
                        when={resolver}
                        fallback={<p style={emptyHintStyle}>{t(messages.discovery.disabled)}</p>}
                      >
                        <Show
                          when={tree().length > 0}
                          fallback={<p style={emptyHintStyle}>{t(messages.discovery.empty)}</p>}
                        >
                          <ul style={listStyle} onMouseLeave={() => hoverNode(null)}>
                            <For each={tree()}>
                              {(node) => (
                                <TreeRow
                                  node={node}
                                  depth={0}
                                  onPick={pick}
                                  onHover={hoverNode}
                                  pickHint={t(messages.discovery.pickHint)}
                                />
                              )}
                            </For>
                          </ul>
                        </Show>
                      </Show>
                    </GlobalGroup>
                  </section>
                }
              >
                {(sel) => (
                  <section style={sectionStyle}>
                    <div style={{ display: 'flex', 'align-items': 'center', gap: '8px' }}>
                      <button type="button" style={backButtonStyle} onClick={back}>
                        ← {t({ ja: 'アプリ全体へ戻る', en: 'Back to application' })}
                      </button>
                      <span style={detailTitleStyle}>{sel().targetId}</span>
                    </div>
                    {/* 祖先への梯子 — 入れ子の内側を選んだとき、親 component へ 1 click で上がる */}
                    <Show when={ancestors().length > 0}>
                      <div style={breadcrumbRowStyle}>
                        <For each={ancestors()}>
                          {(a) => (
                            <button
                              type="button"
                              style={breadcrumbItemStyle}
                              onClick={() => selectElement(a.element, a.componentId)}
                            >
                              ↑ {a.componentId}
                            </button>
                          )}
                        </For>
                      </div>
                    </Show>
                    <Show
                      when={detailFields().length > 0}
                      fallback={
                        <p style={emptyHintStyle}>{t(messages.toolPanel.noKnobsForComponent)}</p>
                      }
                    >
                      <For each={detailFields()}>{(field) => <FieldEditor field={field} />}</For>
                    </Show>
                    {/* 脱出ハッチ — ノブに無い property は class override で (まずノブ、無ければここ) */}
                    <Show when={sel().componentId}>
                      {(cid) => <OtherPropsSection componentId={cid()} />}
                    </Show>
                  </section>
                )}
              </Show>
            </AppEditorPanel>
          </div>
        </Show>
      </div>
    </Portal>
  )
}
