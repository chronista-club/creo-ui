import type { KnobIndex } from './component-fields'
import { componentDisplayName, componentIdOfElement } from './component-id'

/** Creo component DOM tree node (same-level identical components collapse into `count`). */
export interface ComponentTreeNode {
  readonly componentId: string
  readonly label: string
  readonly element: Element
  readonly count: number
  readonly knobCount: number
  readonly children: ComponentTreeNode[]
  readonly key: string
}

interface RawNode {
  componentId: string
  element: Element
  children: RawNode[]
}

function collect(el: Element): RawNode[] {
  const out: RawNode[] = []
  for (const child of Array.from(el.children ?? [])) {
    if ((child as HTMLElement).dataset?.editorLayer !== undefined) continue
    const componentId = componentIdOfElement(child)
    if (componentId) {
      out.push({ componentId, element: child, children: collect(child) })
    } else {
      out.push(...collect(child))
    }
  }
  return out
}

function finalize(nodes: RawNode[], index: KnobIndex, keyPrefix: string): ComponentTreeNode[] {
  const grouped = new Map<string, { first: RawNode; count: number }>()
  for (const n of nodes) {
    const g = grouped.get(n.componentId)
    if (g) g.count++
    else grouped.set(n.componentId, { first: n, count: 1 })
  }
  return [...grouped.entries()].map(([componentId, g]) => {
    const key = keyPrefix ? `${keyPrefix}/${componentId}` : componentId
    return {
      componentId,
      label: componentDisplayName(componentId),
      element: g.first.element,
      count: g.count,
      knobCount: index.byComponent.get(componentId)?.length ?? 0,
      children: finalize(g.first.children, index, key),
      key,
    }
  })
}

export function buildComponentTree(root: Element, index: KnobIndex): ComponentTreeNode[] {
  return finalize(collect(root), index, '')
}
