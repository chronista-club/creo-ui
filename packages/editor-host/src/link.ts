import type { ComponentTreeNode } from './component-tree'
import type {
  ControlShape,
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

/** Default WebSocket endpoint for Editor Link (`vp daemon` sacred port `:32000`). */
export const DEFAULT_LINK_URL = 'ws://127.0.0.1:32000/link'

/** Dedicated standalone `creo-inspector` EmbeddedHub endpoint (`:32010`). */
export const FALLBACK_LINK_URL = 'ws://127.0.0.1:32010/link'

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
  short?: string
  accent?: string
  controlShape?: ControlShape
  centerDetent?: boolean
}

/** DOM-independent subset of SelectionInfo sent over the wire. */
export interface LinkSelection {
  targetId: string
  fieldIds: string[]
  componentId?: string
}

/** DOM-independent component tree node sent over the wire. */
export interface LinkTreeNode {
  id: string
  componentId: string
  label: string
  count: number
  knobCount: number
  children: LinkTreeNode[]
}

/** App-bundled KDL Deck + optional Luau binding script delivered over Editor Link. */
export interface LinkDeckPayload {
  kdl: string
  luau?: string
}

/** Outbound message from surface host to peer/hub. */
export type LinkOutbound =
  | { t: 'hello'; v: number; app: string; surface: string }
  | { t: 'mode'; mode: EditorMode }
  | { t: 'picking'; active: boolean }
  | { t: 'fields'; fields: LinkField[] }
  | { t: 'selection'; selection: LinkSelection | null }
  | { t: 'values'; values: Record<string, unknown> }
  | { t: 'set'; id: string; value: unknown }
  | { t: 'tree'; nodes: LinkTreeNode[] }
  | { t: 'deck'; kdl: string; luau?: string }

/** Inbound command from peer/hub to surface host. */
export type LinkInbound =
  | { t: 'set'; id: string; value: unknown }
  | { t: 'mode'; mode: EditorMode }
  | { t: 'get' }
  | { t: 'pick'; active: boolean }
  | { t: 'reset'; id?: string }
  | { t: 'select_node'; id: string }
  | { t: 'theme_vars'; vars: Record<string, string> }
  | { t: 'clear_theme' }

/** Handshake sent by an external Inspector controller peer to a LinkHub. */
export interface LinkControllerHello {
  t: 'hello'
  v: number
  role: 'controller'
  app: string
  controller: string
}

/** Authoritative surface snapshot pushed from LinkHub to Controller peers. */
export interface LinkSurfaceSnapshot {
  surface: string
  app: string
  mode: EditorMode
  picking: boolean
  fields: LinkField[]
  selection: LinkSelection | null
  values: Record<string, unknown>
  tree: LinkTreeNode[]
  deck?: LinkDeckPayload
}

/** Single changed field entry inside a Review submission. */
export interface LinkReviewChange {
  id: string
  label: string
  cssVar?: string
  initial: unknown
  value: unknown
}

/** Commands sent from Controller peer (`creo-inspector`) to LinkHub. */
export type LinkControllerInbound =
  | LinkControllerHello
  | { t: 'get' }
  | { t: 'focus'; surface: string }
  | { t: 'surface_cmd'; surface: string; cmd: LinkInbound }
  | {
      t: 'review'
      surface: string
      app: string
      targetLane?: string
      note: string
      selection?: LinkSelection | null
      changes: LinkReviewChange[]
    }

/** Events pushed from LinkHub to Controller peer (`creo-inspector`). */
export type LinkControllerOutbound =
  | {
      t: 'hub_state'
      hub: string
      activeSurface: string | null
      surfaces: LinkSurfaceSnapshot[]
      lanes?: string[]
      activeLane?: string | null
    }
  | { t: 'surface_event'; surface: string; event: LinkOutbound }
  | { t: 'review_ack'; ok: boolean; deliveredTo?: string; messageId?: string; error?: string }

/** String message transport abstraction for Editor Link. */
export interface LinkTransport {
  send(text: string): void
  onOpen(cb: () => void): () => void
  onMessage(cb: (text: string) => void): () => void
  isOpen?(): boolean
  close(): void
}

/** Optional element-picking bridge for remote Inspector control. */
export interface LinkPickingBridge {
  active(): boolean
  set(active: boolean): void
  subscribe?(cb: (active: boolean) => void): () => void
}

/** Optional DOM component-tree bridge for remote Inspector discovery. */
export interface LinkTreeBridge {
  snapshot(): LinkTreeNode[]
  select?(id: string): void
}

/** Minimal style target for live ThemeDesigner CSS custom property overrides. */
export interface LinkThemeStyleTarget {
  setProperty(name: string, value: string): void
  removeProperty(name: string): unknown
}

/** Options for {@link installLink}. */
export interface LinkOptions {
  app?: string
  surface?: string
  transport?: LinkTransport
  url?: string | readonly string[]
  picking?: LinkPickingBridge
  tree?: LinkTreeBridge
  themeTarget?: LinkThemeStyleTarget
  /** Optional App-bundled KDL Deck (+ optional Luau binding script) advertised to Creo Inspector. */
  deck?: LinkDeckPayload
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
  if (field.short !== undefined) out.short = field.short
  if (field.accent !== undefined) out.accent = field.accent
  if (field.controlShape !== undefined) out.controlShape = field.controlShape
  if (field.centerDetent !== undefined) out.centerDetent = field.centerDetent
  return out
}

export function toLinkSelection(info: SelectionInfo | null): LinkSelection | null {
  if (!info) return null
  const out: LinkSelection = { targetId: info.targetId, fieldIds: [...info.fieldIds] }
  if (info.componentId !== undefined) out.componentId = info.componentId
  return out
}

export function toLinkTree(nodes: readonly ComponentTreeNode[]): LinkTreeNode[] {
  return nodes.map((node) => ({
    id: node.key,
    componentId: node.componentId,
    label: node.label,
    count: node.count,
    knobCount: node.knobCount,
    children: toLinkTree(node.children),
  }))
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
      if (typeof msg.id !== 'string' || !msg.id || !('value' in msg)) return null
      return { t: 'set', id: msg.id, value: msg.value }
    case 'mode':
      if (msg.mode !== 'on' && msg.mode !== 'off') return null
      return { t: 'mode', mode: msg.mode }
    case 'get':
      return { t: 'get' }
    case 'pick':
      if (typeof msg.active !== 'boolean') return null
      return { t: 'pick', active: msg.active }
    case 'reset':
      if (msg.id === undefined) return { t: 'reset' }
      if (typeof msg.id !== 'string' || !msg.id) return null
      return { t: 'reset', id: msg.id }
    case 'select_node':
      if (typeof msg.id !== 'string' || !msg.id) return null
      return { t: 'select_node', id: msg.id }
    case 'theme_vars': {
      if (!msg.vars || typeof msg.vars !== 'object' || Array.isArray(msg.vars)) return null
      const vars: Record<string, string> = {}
      for (const [k, v] of Object.entries(msg.vars as Record<string, unknown>)) {
        if (!k.startsWith('--color-') || typeof v !== 'string' || !v.trim()) continue
        vars[k] = v
      }
      return { t: 'theme_vars', vars }
    }
    case 'clear_theme':
      return { t: 'clear_theme' }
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
  const transport = opts.transport ?? wsLink(opts.url ?? [DEFAULT_LINK_URL, FALLBACK_LINK_URL])
  const app = opts.app ?? defaultAppName()
  const surface = opts.surface ?? generateSurfaceId()

  let applyingRemote = false
  let suppressModeTree = false
  const appliedThemeVars = new Set<string>()

  function resolveThemeTarget(): LinkThemeStyleTarget | null {
    if (opts.themeTarget) return opts.themeTarget
    if (typeof document !== 'undefined' && document.documentElement) {
      return document.documentElement.style
    }
    return null
  }

  function clearAppliedThemeVars(): void {
    const target = resolveThemeTarget()
    if (target) {
      for (const k of appliedThemeVars) target.removeProperty(k)
    }
    appliedThemeVars.clear()
  }

  function send(msg: LinkOutbound): void {
    try {
      transport.send(JSON.stringify(msg))
    } catch {
      // ignore
    }
  }

  function sendSnapshot(): void {
    send({ t: 'mode', mode: host.mode() })
    if (opts.picking) send({ t: 'picking', active: opts.picking.active() })
    send({ t: 'fields', fields: host.fields().map(toLinkField) })
    send({ t: 'selection', selection: toLinkSelection(host.selection()) })
    send({ t: 'values', values: host.values() })
    if (opts.tree) send({ t: 'tree', nodes: opts.tree.snapshot() })
    if (opts.deck) {
      send(
        opts.deck.luau !== undefined
          ? { t: 'deck', kdl: opts.deck.kdl, luau: opts.deck.luau }
          : { t: 'deck', kdl: opts.deck.kdl },
      )
    }
  }

  function sendHello(): void {
    send({ t: 'hello', v: LINK_VERSION, app, surface })
  }

  function applyInbound(msg: LinkInbound): void {
    switch (msg.t) {
      case 'get':
        sendSnapshot()
        return
      case 'pick':
        if (msg.active && host.mode() === 'off') host.enable()
        opts.picking?.set(msg.active)
        return
      case 'reset': {
        if (msg.id !== undefined) {
          const field = host.getField(msg.id)
          if (
            field &&
            field.type !== 'readonly-text' &&
            field.type !== 'trigger' &&
            !Object.is(host.getValue(field.id), field.initial)
          ) {
            host.setValue(field.id, field.initial)
          }
          return
        }
        for (const field of host.fields()) {
          if (
            field.type !== 'readonly-text' &&
            field.type !== 'trigger' &&
            !Object.is(host.getValue(field.id), field.initial)
          ) {
            host.setValue(field.id, field.initial)
          }
        }
        return
      }
      case 'select_node':
        if (host.mode() === 'off') {
          suppressModeTree = true
          try {
            host.enable()
          } finally {
            suppressModeTree = false
          }
        }
        opts.picking?.set(false)
        opts.tree?.select?.(msg.id)
        if (opts.tree) send({ t: 'tree', nodes: opts.tree.snapshot() })
        return
      case 'theme_vars': {
        const target = resolveThemeTarget()
        if (!target) return
        for (const prev of [...appliedThemeVars]) {
          if (!(prev in msg.vars)) {
            target.removeProperty(prev)
            appliedThemeVars.delete(prev)
          }
        }
        for (const [k, v] of Object.entries(msg.vars)) {
          target.setProperty(k, v)
          appliedThemeVars.add(k)
        }
        return
      }
      case 'clear_theme':
        clearAppliedThemeVars()
        return
      case 'set':
      case 'mode':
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
        return
    }
  }

  const uninstallers: Array<() => void> = [
    host.onAnyChange((id, value) => {
      if (!applyingRemote) send({ t: 'set', id, value })
    }),
    host.onModeChange((mode) => {
      if (!applyingRemote) send({ t: 'mode', mode })
      if (mode === 'on' && !suppressModeTree && opts.tree) {
        send({ t: 'tree', nodes: opts.tree.snapshot() })
      }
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

  if (opts.picking?.subscribe) {
    uninstallers.push(
      opts.picking.subscribe((active) => {
        send({ t: 'picking', active })
      }),
    )
  }

  if (transport.isOpen?.()) {
    sendHello()
    sendSnapshot()
  }

  return () => {
    clearAppliedThemeVars()
    for (const un of uninstallers.reverse()) un()
    try {
      transport.close()
    } catch {
      // ignore
    }
  }
}
