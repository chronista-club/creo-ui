import type { ComponentFieldResolver, ComponentKnob } from './component-fields'
import { componentDisplayName } from './component-id'
import type { EditorHost } from './types'

export interface SelectionHandlersOptions {
  enabled?: () => boolean
  onSelected?: () => void
  host: EditorHost
  resolver?: ComponentFieldResolver
  /** Scope root for selection; clicks outside this element pass through untouched. */
  root?: () => Element | null
}

interface Found {
  element: HTMLElement
  explicitIds: string[] | null
  knobs: ComponentKnob[]
  componentId: string | null
}

/** Installs DOM hover/click selection and ResizeObserver rect tracking (returns cleanup). */
export function installSelectionHandlers(opts: SelectionHandlersOptions): () => void {
  if (typeof document === 'undefined' || typeof window === 'undefined') {
    return () => {}
  }

  const { host, resolver } = opts

  const scopeRoot = (): Element | null => (opts.root ? opts.root() : document.body)

  let observedElement: Element | null = null
  const resizeObserver =
    typeof ResizeObserver !== 'undefined'
      ? new ResizeObserver(() => {
          reRect()
        })
      : null

  function parseFieldIds(el: Element): string[] | null {
    const raw = (el as HTMLElement).dataset?.editorFields
    if (!raw) return null
    const ids = raw
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
    return ids.length > 0 ? ids : null
  }

  // 祖先 walk 優先順: data-editor-fields 明示 bind > knob 付き component > knob 無し最内 component (root 外は fail-closed)
  function findSelectable(el: Element | null): Found | null {
    const root = scopeRoot()
    if (!root || !el || !root.contains(el)) return null

    let cur: Element | null = el
    let emptyComponent: Found | null = null

    while (cur && cur !== root.parentElement) {
      const explicitIds = parseFieldIds(cur)
      if (explicitIds) {
        return {
          element: cur as HTMLElement,
          explicitIds,
          knobs: [],
          componentId: resolver?.componentIdOf(cur) ?? null,
        }
      }

      if (resolver) {
        const knobs = resolver.match(cur)
        if (knobs.length > 0) {
          return {
            element: cur as HTMLElement,
            explicitIds: null,
            knobs,
            componentId: resolver.componentIdOf(cur),
          }
        }
        if (!emptyComponent) {
          const componentId = resolver.componentIdOf(cur)
          if (componentId) {
            emptyComponent = {
              element: cur as HTMLElement,
              explicitIds: null,
              knobs: [],
              componentId,
            }
          }
        }
      }

      cur = cur.parentElement
    }
    return emptyComponent
  }

  function isInsideEditorLayer(el: Element | null): boolean {
    let cur: Element | null = el
    while (cur) {
      if ((cur as HTMLElement).dataset?.editorLayer !== undefined) return true
      cur = cur.parentElement
    }
    return false
  }

  function selectableIdOf(found: Found): string {
    const el = found.element
    const explicit = el.dataset.editorSelectableId
    if (explicit) return explicit
    if (found.componentId) return componentDisplayName(found.componentId)
    if (el.id) return `#${el.id}`
    if (found.explicitIds && found.explicitIds.length > 0) return found.explicitIds.join(',')
    return el.tagName.toLowerCase()
  }

  function previewFieldIds(found: Found): string[] {
    return found.explicitIds ?? found.knobs.map((k) => k.id)
  }

  // click 確定時のみ lazy register し、fallback を選択要素の computed style で解決する
  function commitFieldIds(found: Found): string[] {
    if (found.explicitIds) return found.explicitIds
    if (!resolver || found.knobs.length === 0) return []
    return resolver.register(found.knobs, found.element)
  }

  function updateObserved(el: Element | null): void {
    if (observedElement === el) return
    if (observedElement && resizeObserver) resizeObserver.unobserve(observedElement)
    observedElement = el
    if (el && resizeObserver) resizeObserver.observe(el)
  }

  function reRect(): void {
    const sel = host.selection()
    const el = sel?.element ?? observedElement
    if (!sel || !el) return
    host.select({ ...sel, rect: el.getBoundingClientRect() })
  }

  const unsubSelection = host.onSelectionChange((sel) => {
    updateObserved(sel?.element ?? null)
  })
  updateObserved(host.selection()?.element ?? null)

  const onMouseOver = (e: MouseEvent): void => {
    if (host.mode() !== 'on' || opts.enabled?.() === false) return
    const target = e.target as Element | null
    if (isInsideEditorLayer(target)) {
      host.setHover(null)
      return
    }
    const found = findSelectable(target)
    if (!found) {
      host.setHover(null)
      return
    }
    host.setHover({
      targetId: selectableIdOf(found),
      fieldIds: previewFieldIds(found),
      componentId: found.componentId ?? undefined,
      element: found.element,
      rect: found.element.getBoundingClientRect(),
    })
  }

  const onClick = (e: MouseEvent): void => {
    if (host.mode() !== 'on' || opts.enabled?.() === false) return
    const target = e.target as Element | null
    if (isInsideEditorLayer(target)) return
    const found = findSelectable(target)
    if (!found) {
      host.clearSelection()
      updateObserved(null)
      return
    }
    // picking / selection 有効中のみ capture で Content の click (link 遷移等) を抑止する
    e.preventDefault()
    e.stopPropagation()
    host.select({
      targetId: selectableIdOf(found),
      fieldIds: commitFieldIds(found),
      componentId: found.componentId ?? undefined,
      element: found.element,
      rect: found.element.getBoundingClientRect(),
    })
    updateObserved(found.element)
    host.setHover(null)
    opts.onSelected?.()
  }

  const onRerect = (): void => reRect()

  document.addEventListener('mouseover', onMouseOver)
  document.addEventListener('click', onClick, true)
  window.addEventListener('scroll', onRerect, true)
  window.addEventListener('resize', onRerect)

  return () => {
    unsubSelection()
    document.removeEventListener('mouseover', onMouseOver)
    document.removeEventListener('click', onClick, true)
    window.removeEventListener('scroll', onRerect, true)
    window.removeEventListener('resize', onRerect)
    if (observedElement && resizeObserver) resizeObserver.unobserve(observedElement)
    resizeObserver?.disconnect()
  }
}
