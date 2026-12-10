import type {
  EditorField,
  EditorFieldConstraints,
  EditorFieldType,
  EditorHost,
  EditorMode,
  EditorPersistence,
  EditorRole,
  EditorScope,
  EditorSemantic,
  SelectionInfo,
} from './types'
import { wsLink } from './ws-link'

/** Default WebSocket endpoint for Editor Link. */
export const DEFAULT_LINK_URL = 'ws://127.0.0.1:32000/link'

/** Wire protocol version sent in `hello`. */
export const LINK_VERSION = 1

/** Serializable declarative subset of EditorField. */
export interface LinkField {
  id: string
  label: string
  type: EditorFieldType
  semantic: EditorSemantic
  scope?: EditorScope
  group?: string
  order?: number
  role?: EditorRole
  persistence?: EditorPersistence
  constraints?: EditorFieldConstraints
  initial: unknown
  cssVar?: string
}

/** DOM-independent subset of SelectionInfo sent over the wire. */
export interface LinkSelection {
  targetId: string
  fieldIds: string[]
  componentId?: string
}

/** Outbound message from host to peer. */
export type LinkOutbound =
  | { t: 'hello'; v: number; app: string; surface: string }
  | { t: 'mode'; mode: EditorMode }
  | { t: 'fields'; fields: LinkField[] }
  | { t: 'selection'; selection: LinkSelection | null }
  | { t: 'values'; values: Record<string, unknown> }
  | { t: 'set'; id: string; value: unknown }

/** Inbound command from peer to host. */
export type LinkInbound =
  | { t: 'set'; id: string; value: unknown }
  | { t: 'mode'; mode: EditorMode }
  | { t: 'get' }

/** String message transport abstraction for Editor Link. */
export interface LinkTransport {
  send(text: string): void
  onOpen(cb: () => void): () => void
  onMessage(cb: (text: string) => void): () => void
  isOpen?(): boolean
  close(): void
}

/** Options for {@link installLink}. */
export interface LinkOptions {
  app?: string
  surface?: string
  transport?: LinkTransport
  url?: string
}

export function toLinkField(field: EditorField): LinkField {
  const out: LinkField = {
    id: field.id,
    label: field.label,
    type: field.type,
    semantic: field.semantic,
    initial: field.initial,
  }
  if (field.scope !== undefined) out.scope = field.scope
  if (field.group !== undefined) out.group = field.group
  if (field.order !== undefined) out.order = field.order
  if (field.role !== undefined) out.role = field.role
  if (field.persistence !== undefined) out.persistence = field.persistence
  if (field.constraints !== undefined) out.constraints = field.constraints
  if (field.cssVar !== undefined) out.cssVar = field.cssVar
  return out
}

export function toLinkSelection(info: SelectionInfo | null): LinkSelection | null {
  if (!info) return null
  const out: LinkSelection = { targetId: info.targetId, fieldIds: [...info.fieldIds] }
  if (info.componentId !== undefined) out.componentId = info.componentId
  return out
}

export function parseInbound(text: string): LinkInbound | null {
  let raw: unknown
  try {
    raw = JSON.parse(text)
  } catch {
    return null
  }
  if (!raw || typeof raw !== 'object') return null
  const msg = raw as Record<string, unknown>
  switch (msg.t) {
    case 'set':
      if (typeof msg.id !== 'string' || !('value' in msg)) return null
      return { t: 'set', id: msg.id, value: msg.value }
    case 'mode':
      if (msg.mode !== 'on' && msg.mode !== 'off') return null
      return { t: 'mode', mode: msg.mode }
    case 'get':
      return { t: 'get' }
    default:
      return null
  }
}

function defaultAppName(): string {
  if (typeof document !== 'undefined' && document.title) return document.title
  if (typeof location !== 'undefined' && location.host) return location.host
  return 'editor-host'
}

function generateSurfaceId(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID()
  }
  return `surface-${Math.random().toString(36).slice(2)}-${Date.now().toString(36)}`
}

/** Connects host state to a LinkTransport (returns cleanup). Inbound set/mode are applied without echoing back. */
export function installLink(host: EditorHost, opts: LinkOptions = {}): () => void {
  const transport = opts.transport ?? wsLink(opts.url ?? DEFAULT_LINK_URL)
  const app = opts.app ?? defaultAppName()
  const surface = opts.surface ?? generateSurfaceId()

  let applyingRemote = false

  function send(msg: LinkOutbound): void {
    try {
      transport.send(JSON.stringify(msg))
    } catch {
      // ignore
    }
  }

  function sendSnapshot(): void {
    send({ t: 'mode', mode: host.mode() })
    send({ t: 'fields', fields: host.fields().map(toLinkField) })
    send({ t: 'selection', selection: toLinkSelection(host.selection()) })
    send({ t: 'values', values: host.values() })
  }

  function sendHello(): void {
    send({ t: 'hello', v: LINK_VERSION, app, surface })
  }

  function applyInbound(msg: LinkInbound): void {
    if (msg.t === 'get') {
      sendSnapshot()
      return
    }
    applyingRemote = true
    try {
      if (msg.t === 'set') {
        if (host.getField(msg.id)) host.setValue(msg.id, msg.value)
      } else if (msg.mode === 'on') {
        host.enable()
      } else {
        host.disable()
      }
    } finally {
      applyingRemote = false
    }
  }

  const uninstallers: Array<() => void> = [
    host.onAnyChange((id, value) => {
      if (!applyingRemote) send({ t: 'set', id, value })
    }),
    host.onModeChange((mode) => {
      if (!applyingRemote) send({ t: 'mode', mode })
    }),
    host.onFieldsChange((fields) => {
      send({ t: 'fields', fields: fields.map(toLinkField) })
    }),
    // applyingRemote 中も selection 変化は送る (remote mode off の副作用による clear を相手へ伝えるため)
    host.onSelectionChange((selection) => {
      send({ t: 'selection', selection: toLinkSelection(selection) })
    }),
    transport.onOpen(() => {
      sendHello()
      sendSnapshot()
    }),
    transport.onMessage((text) => {
      const msg = parseInbound(text)
      if (msg) applyInbound(msg)
    }),
  ]

  if (transport.isOpen?.()) {
    sendHello()
    sendSnapshot()
  }

  return () => {
    for (const un of uninstallers.reverse()) un()
    try {
      transport.close()
    } catch {
      // ignore
    }
  }
}
