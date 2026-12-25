import { createSignal } from 'solid-js'
import type {
  EditorField,
  EditorFieldConstraints,
  EditorHost,
  EditorHostConfig,
  EditorIssue,
  EditorMode,
  EditorRole,
  EditorSemantic,
  EditorWriteResult,
  SelectionInfo,
} from './types'

const DEFAULT_NAMESPACE = '@chronista-club/creo-ui-editor-host'
const STORAGE_SCHEMA_VERSION = 1

function persistKey(namespace: string, id: string): string {
  return `${namespace}:field:${id}`
}

type ValidationOutcome<T> =
  | { readonly ok: true; readonly value: T; readonly clamped: boolean; readonly message?: string }
  | { readonly ok: false; readonly reason: string }

function validateFieldValue<T>(field: EditorField<T>, raw: unknown): ValidationOutcome<T> {
  if (raw === undefined && field.initial === undefined) {
    return { ok: true, value: raw as T, clamped: false }
  }

  switch (field.type) {
    case 'number': {
      if (typeof raw !== 'number' || !Number.isFinite(raw)) {
        return { ok: false, reason: `Field "${field.id}" expects a finite number` }
      }
      const min = field.constraints?.min
      const max = field.constraints?.max
      if (
        typeof min === 'number' &&
        Number.isFinite(min) &&
        typeof max === 'number' &&
        Number.isFinite(max) &&
        min > max
      ) {
        return {
          ok: false,
          reason: `Field "${field.id}" has invalid constraints (min ${min} > max ${max})`,
        }
      }
      let next = raw
      let clamped = false
      if (typeof min === 'number' && Number.isFinite(min) && next < min) {
        next = min
        clamped = true
      }
      if (typeof max === 'number' && Number.isFinite(max) && next > max) {
        next = max
        clamped = true
      }
      return {
        ok: true,
        value: next as T,
        clamped,
        message: clamped ? `Field "${field.id}" clamped from ${raw} to ${next}` : undefined,
      }
    }
    case 'boolean': {
      if (typeof raw !== 'boolean') {
        return { ok: false, reason: `Field "${field.id}" expects a boolean` }
      }
      return { ok: true, value: raw as T, clamped: false }
    }
    case 'select': {
      if (typeof raw !== 'string') {
        return { ok: false, reason: `Field "${field.id}" expects a string option` }
      }
      const options = field.constraints?.options
      if (options && options.length > 0 && !options.includes(raw)) {
        return {
          ok: false,
          reason: `Field "${field.id}" value "${raw}" is not in allowed options [${options.join(', ')}]`,
        }
      }
      return { ok: true, value: raw as T, clamped: false }
    }
    case 'string':
    case 'color':
    case 'readonly-text': {
      if (typeof raw !== 'string') {
        return { ok: false, reason: `Field "${field.id}" expects a string` }
      }
      return { ok: true, value: raw as T, clamped: false }
    }
    case 'trigger':
      return { ok: true, value: raw as T, clamped: false }
  }
}

function areConstraintsCompatible(
  a: EditorFieldConstraints | undefined,
  b: EditorFieldConstraints | undefined,
): boolean {
  if (a === b) return true
  const minA = a?.min
  const minB = b?.min
  const maxA = a?.max
  const maxB = b?.max
  const stepA = a?.step
  const stepB = b?.step
  const unitA = a?.unit
  const unitB = b?.unit
  if (
    !Object.is(minA, minB) ||
    !Object.is(maxA, maxB) ||
    !Object.is(stepA, stepB) ||
    !Object.is(unitA, unitB)
  ) {
    return false
  }
  const optsA = a?.options
  const optsB = b?.options
  if (!optsA && !optsB) return true
  if (!optsA || !optsB || optsA.length !== optsB.length) return false
  for (let i = 0; i < optsA.length; i++) {
    if (optsA[i] !== optsB[i]) return false
  }
  return true
}

function checkFieldCompatibility(existing: EditorField, incoming: EditorField): string | null {
  if (existing.type !== incoming.type) return 'type'
  if (!areConstraintsCompatible(existing.constraints, incoming.constraints)) return 'constraints'
  if (existing.cssVar !== incoming.cssVar) return 'cssVar'
  if ((existing.persistence ?? 'ephemeral') !== (incoming.persistence ?? 'ephemeral')) {
    return 'persistence'
  }
  if (existing.semantic !== incoming.semantic) return 'semantic'
  if ((existing.scope ?? 'instance') !== (incoming.scope ?? 'instance')) return 'scope'
  if (existing.label !== incoming.label) return 'label'
  if (existing.group !== incoming.group) return 'group'
  if (existing.role !== incoming.role) return 'role'
  if (existing.order !== incoming.order) return 'order'
  return null
}

function readPersisted<T>(
  namespace: string,
  field: EditorField<T>,
  reportIssue: (issue: EditorIssue) => void,
): { readonly hasValue: true; readonly value: T } | { readonly hasValue: false } {
  if (field.persistence !== 'localStorage') return { hasValue: false }
  if (typeof localStorage === 'undefined') return { hasValue: false }

  let raw: string | null
  try {
    raw = localStorage.getItem(persistKey(namespace, field.id))
  } catch (err) {
    reportIssue({
      kind: 'restore-failed',
      fieldId: field.id,
      message: `Failed to read localStorage for "${field.id}"`,
      resolvedValue: field.initial,
      cause: err,
    })
    return { hasValue: false }
  }
  if (raw === null) return { hasValue: false }

  let parsed: unknown
  try {
    parsed = JSON.parse(raw)
  } catch (err) {
    reportIssue({
      kind: 'restore-failed',
      fieldId: field.id,
      message: `Malformed JSON in localStorage for "${field.id}"`,
      rawValue: raw,
      resolvedValue: field.initial,
      cause: err,
    })
    return { hasValue: false }
  }

  const decoded =
    parsed !== null &&
    typeof parsed === 'object' &&
    !Array.isArray(parsed) &&
    '$creo' in parsed &&
    'v' in parsed
      ? (parsed as { $creo: unknown; v: unknown }).v
      : parsed

  const checked = validateFieldValue(field, decoded)
  if (!checked.ok) {
    reportIssue({
      kind: 'restore-failed',
      fieldId: field.id,
      message: checked.reason,
      rawValue: decoded,
      resolvedValue: field.initial,
    })
    return { hasValue: false }
  }

  if (checked.clamped) {
    reportIssue({
      kind: 'clamped-value',
      fieldId: field.id,
      message: checked.message ?? `Persisted value for "${field.id}" was clamped`,
      rawValue: decoded,
      resolvedValue: checked.value,
    })
  }

  return { hasValue: true, value: checked.value }
}

function writePersisted<T>(
  namespace: string,
  field: EditorField<T>,
  value: T,
  reportIssue: (issue: EditorIssue) => void,
): boolean {
  if (field.persistence !== 'localStorage') return true
  if (typeof localStorage === 'undefined') return false
  try {
    localStorage.setItem(
      persistKey(namespace, field.id),
      JSON.stringify({ $creo: STORAGE_SCHEMA_VERSION, v: value }),
    )
    return true
  } catch (err) {
    reportIssue({
      kind: 'persist-failed',
      fieldId: field.id,
      message: `Failed to persist "${field.id}" to localStorage`,
      rawValue: value,
      resolvedValue: value,
      cause: err,
    })
    return false
  }
}

function applyCssVar<T>(field: EditorField<T>, value: T): void {
  if (!field.cssVar) return
  if (typeof document === 'undefined') return
  if (value === undefined) {
    document.documentElement.style.removeProperty(field.cssVar)
    return
  }
  const unit = field.constraints?.unit ?? ''
  const formatted = typeof value === 'boolean' ? (value ? '1' : '0') : `${String(value)}${unit}`
  document.documentElement.style.setProperty(field.cssVar, formatted)
}

interface FieldOwner {
  readonly token: symbol
  readonly apply?: (value: unknown) => void
}

interface FieldEntry {
  field: EditorField
  owners: FieldOwner[]
}

export function createEditorHost(config: EditorHostConfig = {}): EditorHost {
  const namespace = config.localStorageNamespace ?? DEFAULT_NAMESPACE

  let currentMode: EditorMode = config.initialMode ?? 'off'
  let currentFields: EditorField[] = []
  let currentValues: Record<string, unknown> = {}
  let currentSelection: SelectionInfo | null = null
  let currentHover: SelectionInfo | null = null
  let currentLastIssue: EditorIssue | null = null

  const fieldEntries = new Map<string, FieldEntry>()

  const [modeSig, setMode] = createSignal<EditorMode>(currentMode, {
    ownedWrite: true,
  })
  const [fieldsSig, setFields] = createSignal<EditorField[]>(currentFields, { ownedWrite: true })
  const [valuesSig, setValues] = createSignal<Record<string, unknown>>(currentValues, {
    ownedWrite: true,
  })
  const [selectionSig, setSelectionSignal] = createSignal<SelectionInfo | null>(currentSelection, {
    ownedWrite: true,
  })
  const [hoverSig, setHoverSignal] = createSignal<SelectionInfo | null>(currentHover, {
    ownedWrite: true,
  })
  const [lastIssueSig, setLastIssue] = createSignal<EditorIssue | null>(currentLastIssue, {
    ownedWrite: true,
  })

  const mode = (): EditorMode => {
    modeSig()
    return currentMode
  }
  const fields = (): EditorField[] => {
    fieldsSig()
    return currentFields
  }
  const values = (): Record<string, unknown> => {
    valuesSig()
    return currentValues
  }
  const selection = (): SelectionInfo | null => {
    selectionSig()
    return currentSelection
  }
  const hover = (): SelectionInfo | null => {
    hoverSig()
    return currentHover
  }
  const lastIssue = (): EditorIssue | null => {
    lastIssueSig()
    return currentLastIssue
  }

  const subscribers = new Map<string, Set<(value: unknown) => void>>()
  const anyChangeListeners = new Set<(id: string, value: unknown) => void>()
  const issueListeners = new Set<(issue: EditorIssue) => void>()
  // Plain callbacks for non-Solid consumers (e.g. Link) running outside reactive owner tracking.
  const modeListeners = new Set<(mode: EditorMode) => void>()
  const fieldsListeners = new Set<(fields: EditorField[]) => void>()
  const selectionListeners = new Set<(selection: SelectionInfo | null) => void>()

  function addListener<L>(set: Set<L>, listener: L): () => void {
    set.add(listener)
    return () => {
      set.delete(listener)
    }
  }

  function reportIssue(issue: EditorIssue): void {
    currentLastIssue = issue
    setLastIssue(issue)
    config.onIssue?.(issue)
    for (const listener of issueListeners) listener(issue)
  }

  function notifySubscribers(id: string, value: unknown): void {
    const set = subscribers.get(id)
    if (set) {
      for (const listener of set) listener(value)
    }
    for (const listener of anyChangeListeners) listener(id, value)
  }

  function getField(id: string): EditorField | undefined {
    return fieldEntries.get(id)?.field
  }

  function getValue<T>(id: string): T | undefined {
    return currentValues[id] as T | undefined
  }

  function setValue<T>(id: string, value: T, options?: { silent?: boolean }): EditorWriteResult<T> {
    const entry = fieldEntries.get(id)
    if (!entry) {
      return { ok: false, applied: false, value: undefined }
    }

    const hadPrev = Object.hasOwn(currentValues, id)
    const prevValue = currentValues[id]

    const checked = validateFieldValue(entry.field as EditorField<T>, value)
    if (!checked.ok) {
      const issue: EditorIssue = {
        kind: 'invalid-value',
        fieldId: id,
        message: checked.reason,
        rawValue: value,
        resolvedValue: prevValue,
      }
      reportIssue(issue)
      return {
        ok: false,
        applied: false,
        value: prevValue as T | undefined,
        error: issue,
      }
    }

    if (checked.clamped) {
      reportIssue({
        kind: 'clamped-value',
        fieldId: id,
        message: checked.message ?? `Field "${id}" value was clamped`,
        rawValue: value,
        resolvedValue: checked.value,
      })
    }

    const resolved = checked.value
    const appliedOwners: FieldOwner[] = []
    for (const owner of entry.owners) {
      if (!owner.apply) continue
      try {
        owner.apply(resolved)
        appliedOwners.push(owner)
      } catch (err) {
        if (hadPrev) {
          for (const prevOwner of appliedOwners) {
            try {
              prevOwner.apply?.(prevValue)
            } catch {
              // ignore secondary rollback failure
            }
          }
          applyCssVar(entry.field, prevValue)
        }
        const issue: EditorIssue = {
          kind: 'target-write-failed',
          fieldId: id,
          message: err instanceof Error ? err.message : String(err),
          rawValue: value,
          resolvedValue: prevValue,
          cause: err,
        }
        reportIssue(issue)
        return {
          ok: false,
          applied: false,
          clamped: checked.clamped,
          persisted: false,
          value: prevValue as T | undefined,
          error: issue,
        }
      }
    }

    currentValues = { ...currentValues, [id]: resolved }
    setValues(currentValues)
    applyCssVar(entry.field, resolved)
    const persisted = writePersisted(namespace, entry.field, resolved, reportIssue)
    if (!options?.silent) notifySubscribers(id, resolved)
    return {
      ok: true,
      applied: true,
      clamped: checked.clamped,
      persisted,
      value: resolved,
    }
  }

  function onAnyChange(listener: (id: string, value: unknown) => void): () => void {
    anyChangeListeners.add(listener)
    return () => {
      anyChangeListeners.delete(listener)
    }
  }

  function subscribe<T>(id: string, listener: (value: T) => void): () => void {
    const wrapped = (value: unknown): void => listener(value as T)
    let set = subscribers.get(id)
    if (!set) {
      set = new Set()
      subscribers.set(id, set)
    }
    set.add(wrapped)
    return () => {
      const s = subscribers.get(id)
      if (!s) return
      s.delete(wrapped)
      if (s.size === 0) subscribers.delete(id)
    }
  }

  function notifyFields(): void {
    const list = currentFields
    for (const listener of fieldsListeners) listener(list)
  }

  function rebuildFieldsList(): void {
    currentFields = Array.from(fieldEntries.values(), (e) => e.field)
    setFields(currentFields)
  }

  function invokeInitialApply(
    applyFn: ((value: unknown) => void) | undefined,
    fieldId: string,
    value: unknown,
  ): void {
    if (!applyFn) return
    try {
      applyFn(value)
    } catch (err) {
      reportIssue({
        kind: 'target-write-failed',
        fieldId,
        message: err instanceof Error ? err.message : String(err),
        rawValue: value,
        resolvedValue: value,
        cause: err,
      })
    }
  }

  function register(newFields: EditorField[]): () => void {
    // Pass 1: Atomic compatibility check across existing active entries AND within this batch
    const stagedDefs = new Map<string, EditorField>()
    for (const incoming of newFields) {
      const active = fieldEntries.get(incoming.id)?.field ?? stagedDefs.get(incoming.id)
      if (active) {
        const conflict = checkFieldCompatibility(active, incoming)
        if (conflict !== null) {
          throw new Error(
            `[editor-host] Incompatible field definition for "${incoming.id}" (conflicting "${conflict}")`,
          )
        }
      } else {
        stagedDefs.set(incoming.id, incoming)
      }
    }

    // Pass 2: Commit owners and resolve initial / retained / persisted values
    const batchTokens: Array<{ readonly id: string; readonly token: symbol }> = []
    const nextValues = { ...currentValues }
    let addedCount = 0

    for (const field of newFields) {
      const token = Symbol(`owner:${field.id}`)
      batchTokens.push({ id: field.id, token })
      const ownerRecord: FieldOwner = {
        token,
        apply: field.apply as ((value: unknown) => void) | undefined,
      }

      const existing = fieldEntries.get(field.id)
      if (existing) {
        existing.owners.push(ownerRecord)
        const authoritative = Object.hasOwn(nextValues, field.id)
          ? nextValues[field.id]
          : existing.field.initial
        invokeInitialApply(ownerRecord.apply, field.id, authoritative)
        continue
      }

      fieldEntries.set(field.id, { field, owners: [ownerRecord] })
      addedCount += 1

      let initialValue: unknown
      if (Object.hasOwn(nextValues, field.id)) {
        // Retained across previous full unregister (including explicit `undefined`)
        initialValue = nextValues[field.id]
      } else {
        const persisted = readPersisted(namespace, field, reportIssue)
        if (persisted.hasValue) {
          initialValue = persisted.value
        } else {
          const checkedInitial = validateFieldValue(field, field.initial)
          if (checkedInitial.ok) {
            if (checkedInitial.clamped) {
              reportIssue({
                kind: 'clamped-value',
                fieldId: field.id,
                message: checkedInitial.message ?? `Initial value for "${field.id}" was clamped`,
                rawValue: field.initial,
                resolvedValue: checkedInitial.value,
              })
            }
            initialValue = checkedInitial.value
          } else {
            initialValue = field.initial
          }
        }
        nextValues[field.id] = initialValue
      }

      applyCssVar(field, initialValue)
      invokeInitialApply(ownerRecord.apply, field.id, initialValue)
    }

    currentValues = nextValues
    setValues(currentValues)
    if (addedCount > 0) {
      rebuildFieldsList()
      notifyFields()
    }

    let released = false
    return () => {
      if (released) return
      released = true

      let removedFields = 0
      for (const { id, token } of batchTokens) {
        const entry = fieldEntries.get(id)
        if (!entry) continue
        const nextOwners = entry.owners.filter((o) => o.token !== token)
        if (nextOwners.length === 0) {
          fieldEntries.delete(id)
          removedFields += 1
        } else {
          entry.owners = nextOwners
        }
      }

      if (removedFields > 0) {
        rebuildFieldsList()
        notifyFields()
      }
      // Retain values and persisted entries across unregister so remounts preserve edits.
    }
  }

  function applySelection(info: SelectionInfo | null): void {
    if (info === currentSelection) return
    currentSelection = info
    setSelectionSignal(info)
    for (const listener of selectionListeners) listener(info)
  }

  function select(info: SelectionInfo | null): void {
    applySelection(info)
  }

  function clearSelection(): void {
    applySelection(null)
  }

  function setHover(info: SelectionInfo | null): void {
    currentHover = info
    setHoverSignal(info)
  }

  function applyMode(next: EditorMode): void {
    if (next === currentMode) return
    currentMode = next
    setMode(next)
    for (const listener of modeListeners) listener(next)
  }

  function enable(): void {
    applyMode('on')
  }

  function disable(): void {
    applyMode('off')
    // Clear selection/hover on mode off while preserving field values.
    applySelection(null)
    currentHover = null
    setHoverSignal(null)
  }

  function toggle(): void {
    if (currentMode === 'on') {
      disable()
    } else {
      enable()
    }
  }

  function listFields(filter?: { semantic?: EditorSemantic; role?: EditorRole }): EditorField[] {
    let list = currentFields
    if (filter?.semantic) list = list.filter((f) => f.semantic === filter.semantic)
    if (filter?.role) list = list.filter((f) => f.role === filter.role)
    return list
  }

  const host: EditorHost = {
    mode,
    enable,
    disable,
    toggle,
    namespace,

    register,
    getField,
    fields,

    getValue,
    setValue,
    values,
    subscribe,
    onAnyChange,

    lastIssue,
    onIssue: (listener) => addListener(issueListeners, listener),
    reportIssue,

    selection,
    hover,
    select,
    clearSelection,
    setHover,

    onModeChange: (listener) => addListener(modeListeners, listener),
    onFieldsChange: (listener) => addListener(fieldsListeners, listener),
    onSelectionChange: (listener) => addListener(selectionListeners, listener),

    mcp: {
      listFields,
      getValue,
      setValue,
      mode: () => mode(),
      enable,
      disable,
    },
  }

  return host
}
