import type { Accessor } from 'solid-js'
import { useEditorHost } from './provider'
import type { EditorMode, SelectionInfo } from './types'

/** Create a ref callback setting `data-editor-fields` (and optional `data-editor-selectable-id`) from binders. */
export function useEditorSelectable(props: {
  binders?: readonly { id: string }[]
  id?: string
}): (el: HTMLElement) => void {
  return (el: HTMLElement): void => {
    const ids = props.binders?.map((b) => b.id) ?? []
    if (ids.length > 0) el.dataset.editorFields = ids.join(',')
    if (props.id) el.dataset.editorSelectableId = props.id
  }
}

export function useEditorMode(): Accessor<EditorMode> {
  const host = useEditorHost()
  return host.mode
}

export function useEditorSelection(): Accessor<SelectionInfo | null> {
  const host = useEditorHost()
  return host.selection
}

export function useEditorHover(): Accessor<SelectionInfo | null> {
  const host = useEditorHost()
  return host.hover
}
