import { type Accessor, createEffect, createRoot, untrack } from 'solid-js'
import type { EditorHost, EditorIssue } from './types'

/** Read/write data source abstraction bound to an editor control via `bind()`. */
export interface Target<T> {
  readonly id: string
  readonly initial: T
  get(): T
  set(value: T): void
  subscribe?(listener: (value: T) => void): () => void
}

/** Target backed by a string CSS custom property on `:root`. */
export function cssVarTarget(id: string, cssVar: string, initial: string): Target<string> {
  return {
    id,
    initial,
    get: () => {
      if (typeof document === 'undefined') return initial
      const raw = document.documentElement.style.getPropertyValue(cssVar).trim()
      return raw || initial
    },
    set: (v) => {
      if (typeof document === 'undefined') return
      document.documentElement.style.setProperty(cssVar, v)
    },
  }
}

/** Target backed by a numeric CSS custom property (with unit) on `:root`. */
export function cssVarNumberTarget(
  id: string,
  cssVar: string,
  initial: number,
  unit = 'px',
): Target<number> {
  return {
    id,
    initial,
    get: () => {
      if (typeof document === 'undefined') return initial
      const raw = document.documentElement.style.getPropertyValue(cssVar).trim()
      if (!raw) return initial
      const n = Number.parseFloat(raw)
      return Number.isFinite(n) ? n : initial
    },
    set: (v) => {
      if (typeof document === 'undefined') return
      document.documentElement.style.setProperty(cssVar, `${v}${unit}`)
    },
  }
}

/**
 * Target backed by a SolidJS signal accessor and setter.
 * Includes reactive `subscribe` tracking with clean `createRoot` disposal so direct app-side
 * signal updates automatically propagate to `EditorHost` and external `creo-inspector` / ROTO.
 */
export function signalTarget<T>(
  id: string,
  accessor: Accessor<T>,
  setter: (value: T) => void,
): Target<T> {
  const initial = untrack(accessor)
  return {
    id,
    initial,
    get: () => accessor(),
    set: (v) => setter(v),
    subscribe: (listener) =>
      createRoot((dispose) => {
        let lastSeen = untrack(accessor)
        createEffect(
          () => accessor(),
          (val) => {
            if (Object.is(val, lastSeen)) return
            lastSeen = val
            listener(val)
          },
        )
        return dispose
      }),
  }
}

export interface LocalStorageTargetOptions<T> {
  namespace?: string
  validate?: (raw: unknown) => raw is T
  onIssue?: (issue: EditorIssue) => void
}

const STORAGE_SCHEMA_VERSION = 1

function matchesInitialPrimitiveType<T>(value: unknown, initial: T): value is T {
  const expectedType = typeof initial
  if (expectedType === 'number' || expectedType === 'string' || expectedType === 'boolean') {
    if (typeof value !== expectedType) return false
    if (expectedType === 'number' && !Number.isFinite(value as number)) return false
    return true
  }
  return true
}

/** Target persisted as versioned JSON in localStorage (in-memory fallback + observable issues). */
export function localStorageTarget<T>(
  id: string,
  initial: T,
  namespaceOrOptions: string | LocalStorageTargetOptions<T> = '@chronista-club/creo-ui-editor-host',
): Target<T> {
  const opts: LocalStorageTargetOptions<T> =
    typeof namespaceOrOptions === 'string' ? { namespace: namespaceOrOptions } : namespaceOrOptions
  const namespace = opts.namespace ?? '@chronista-club/creo-ui-editor-host'
  const key = `${namespace}:target:${id}`
  let fallback = initial
  const listeners = new Set<(v: T) => void>()

  const isValid = (candidate: unknown): candidate is T => {
    if (opts.validate) return opts.validate(candidate)
    return matchesInitialPrimitiveType(candidate, initial)
  }

  const read = (): T => {
    if (typeof localStorage === 'undefined') return fallback
    let raw: string | null
    try {
      raw = localStorage.getItem(key)
    } catch (err) {
      opts.onIssue?.({
        kind: 'restore-failed',
        fieldId: id,
        message: 'localStorage read failed',
        resolvedValue: fallback,
        cause: err,
      })
      return fallback
    }
    if (raw === null) return fallback

    let parsed: unknown
    try {
      parsed = JSON.parse(raw)
    } catch (err) {
      opts.onIssue?.({
        kind: 'restore-failed',
        fieldId: id,
        message: 'Stored JSON is malformed',
        rawValue: raw,
        resolvedValue: fallback,
        cause: err,
      })
      return fallback
    }

    const unwrapped =
      parsed !== null &&
      typeof parsed === 'object' &&
      !Array.isArray(parsed) &&
      '$creo' in parsed &&
      'v' in parsed
        ? (parsed as { $creo: unknown; v: unknown }).v
        : parsed

    if (!isValid(unwrapped)) {
      opts.onIssue?.({
        kind: 'restore-failed',
        fieldId: id,
        message: 'Stored value failed type/schema validation',
        rawValue: unwrapped,
        resolvedValue: fallback,
      })
      return fallback
    }
    return unwrapped
  }

  const write = (v: T): void => {
    const changed = !Object.is(fallback, v)
    fallback = v
    if (typeof localStorage !== 'undefined') {
      try {
        localStorage.setItem(key, JSON.stringify({ $creo: STORAGE_SCHEMA_VERSION, v }))
      } catch (err) {
        opts.onIssue?.({
          kind: 'persist-failed',
          fieldId: id,
          message: 'localStorage write failed',
          rawValue: v,
          resolvedValue: v,
          cause: err,
        })
      }
    }
    if (changed) {
      for (const listener of listeners) listener(v)
    }
  }

  return {
    id,
    initial,
    get: read,
    set: write,
    subscribe: (listener) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
  }
}

/** In-memory target with change subscription support. */
export function ephemeralTarget<T>(id: string, initial: T): Target<T> {
  let value = initial
  const listeners = new Set<(v: T) => void>()

  return {
    id,
    initial,
    get: () => value,
    set: (v) => {
      if (Object.is(value, v)) return
      value = v
      for (const listener of listeners) listener(v)
    },
    subscribe: (listener) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
  }
}

/** Target backed directly by `EditorHost` field state and subscriptions. */
export function editorHostTarget<T>(id: string, host: EditorHost, initial: T): Target<T> {
  return {
    id,
    initial,
    get: () => {
      const v = host.getValue<T>(id)
      return v === undefined ? initial : v
    },
    set: (v) => {
      host.setValue<T>(id, v)
    },
    subscribe: (listener) => host.subscribe<T>(id, listener),
  }
}
