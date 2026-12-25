import type { Accessor } from 'solid-js'
import type { LinkOptions } from './link'

/** Region semantic axis for grouping editor fields. */
export type EditorSemantic = 'global' | 'source' | 'tool' | 'utility'

export type EditorRole = 'dev' | 'user' | 'agent'

/** Field value persistence strategy. */
export type EditorPersistence = 'ephemeral' | 'localStorage' | 'user-scoped' | 'per-project'

export type EditorFieldType =
  | 'number'
  | 'color'
  | 'string'
  | 'boolean'
  | 'select'
  | 'readonly-text'
  | 'trigger'

/** Wire-level physical control shape contract (`Knob` / `Fader` / `Toggle` / `Trigger`). */
export type ControlShape = 'knob' | 'fader' | 'toggle' | 'trigger'

export type EditorIssueKind =
  | 'invalid-value'
  | 'clamped-value'
  | 'restore-failed'
  | 'persist-failed'
  | 'target-read-failed'
  | 'target-write-failed'

export interface EditorIssue {
  readonly kind: EditorIssueKind
  readonly fieldId: string
  readonly message: string
  readonly rawValue?: unknown
  readonly resolvedValue?: unknown
  readonly cause?: unknown
}

export interface EditorWriteResult<T = unknown> {
  readonly ok: boolean
  readonly applied: boolean
  readonly clamped?: boolean
  readonly persisted?: boolean
  readonly value: T | undefined
  readonly error?: EditorIssue
}

export interface EditorFieldConstraints {
  min?: number
  max?: number
  step?: number
  unit?: string
  options?: readonly string[]
}

/** Declarative definition of an editable field registered with EditorHost. */
// biome-ignore lint/suspicious/noExplicitAny: default any で異なる T を同配列に入れる variance 緩和 — consumer は明示型で安全
export interface EditorField<T = any> {
  id: string
  label: string
  type: EditorFieldType
  semantic: EditorSemantic
  /** Edit blast radius; defaults to `'instance'`. */
  scope?: EditorScope
  group?: string
  initial: T
  constraints?: EditorFieldConstraints
  role?: EditorRole
  persistence?: EditorPersistence
  order?: number
  cssVar?: string
  /** Optional `1..=12` printable-ASCII key shared 1:1 between ROTO track LCD and Inspector Ground UI (e.g. `"A1 UNFOLD"`). */
  short?: string
  /** Optional `#RRGGBB` group/hardware accent color hint. */
  accent?: string
  /** Optional physical control shape contract hint for external Inspector / hardware projection. */
  controlShape?: ControlShape
  /** Marks a rotary knob as having a bipolar center-detent click. */
  centerDetent?: boolean
  /** Declarative side-effect callback invoked on value changes. */
  apply?: (value: T) => void
}

/** Active or hovered element selection metadata. */
export interface SelectionInfo {
  targetId: string
  fieldIds: string[]
  /** Resolved creo-ui component ID (e.g. `'error-boundary'`), if matched. */
  componentId?: string
  element?: Element
  rect: DOMRect
}

export type EditorMode = 'on' | 'off'

/** Blast radius of a field edit: design-system `'token'`, all instances of a `'component'`, or single `'instance'`. */
export type EditorScope = 'token' | 'component' | 'instance'

export interface EditorShortcut {
  ctrl?: boolean
  shift?: boolean
  alt?: boolean
  meta?: boolean
  key: string
}

export interface EditorHostConfig {
  /** Mode toggle shortcut (default: Ctrl+Shift+E). */
  shortcut?: EditorShortcut
  /** Key prefix for localStorage persistence (default: `"@chronista-club/creo-ui-editor-host"`). */
  localStorageNamespace?: string
  initialMode?: EditorMode
  /** Expose `window[consoleName]` REPL API (defaults to true on localhost). */
  exposeConsole?: boolean
  consoleName?: string
  /** Sync editor state with `location.hash`. */
  urlSync?: {
    autoApply?: boolean
    autoSync?: boolean
    key?: string
    onlyChanged?: boolean
  }
  /** Eagerly scan CSSOM on mount and bind `--_<component>__<knob>` tweak vars (default: false). */
  discoverTweaks?: boolean
  /** Restrict discovery and click selection to this root selector/element (fail-closed if missing). */
  selectionRoot?: string | (() => Element | null)
  /** Lazily resolve component tweak vars from CSSOM on selection (default: true). */
  discoverComponents?: boolean
  /** Sync field values across tabs via BroadcastChannel (default: false). */
  crossTab?: boolean
  crossTabChannel?: string
  /** Sync host state over WebSocket Editor Link (`DEFAULT_LINK_URL` when `true`; default: false). */
  link?: boolean | LinkOptions
  /** Optional observer for validation, clamping, persistence, or target read/write issues. */
  onIssue?: (issue: EditorIssue) => void
}

/** Minimal programmatic API exposed at `EditorHost.mcp` for agents and MCP tools. */
export interface EditorHostMcpApi {
  listFields(filter?: { semantic?: EditorSemantic; role?: EditorRole }): EditorField[]
  getValue<T>(id: string): T | undefined
  setValue<T>(id: string, value: T): EditorWriteResult<T>
  mode(): EditorMode
  enable(): void
  disable(): void
}

/** Reactive Editor Mode host state, field registry, selection, and change subscriptions. */
export interface EditorHost {
  readonly mode: Accessor<EditorMode>
  enable(): void
  disable(): void
  toggle(): void
  /** Key prefix used for localStorage persistence. */
  readonly namespace: string
  /** Registers fields and returns an idempotent, owner-scoped unregister cleanup function. */
  register(fields: EditorField[]): () => void
  getField(id: string): EditorField | undefined
  readonly fields: Accessor<EditorField[]>
  getValue<T>(id: string): T | undefined
  /** Validates, clamps, and updates a field value (`silent: true` skips subscriber/anyChange notifications). */
  setValue<T>(id: string, value: T, options?: { silent?: boolean }): EditorWriteResult<T>
  readonly values: Accessor<Record<string, unknown>>
  subscribe<T>(id: string, listener: (value: T) => void): () => void
  onAnyChange(listener: (id: string, value: unknown) => void): () => void
  readonly lastIssue: Accessor<EditorIssue | null>
  onIssue(listener: (issue: EditorIssue) => void): () => void
  reportIssue(issue: EditorIssue): void
  readonly selection: Accessor<SelectionInfo | null>
  readonly hover: Accessor<SelectionInfo | null>
  select(info: SelectionInfo | null): void
  clearSelection(): void
  setHover(info: SelectionInfo | null): void
  onModeChange(listener: (mode: EditorMode) => void): () => void
  onFieldsChange(listener: (fields: EditorField[]) => void): () => void
  onSelectionChange(listener: (selection: SelectionInfo | null) => void): () => void
  readonly mcp: EditorHostMcpApi
}
