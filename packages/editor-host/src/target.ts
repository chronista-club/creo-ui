import type { Accessor } from 'solid-js'
import type { EditorHost } from './types'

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

/** Target backed by a SolidJS signal accessor and setter. */
export function signalTarget<T>(
  id: string,
  accessor: Accessor<T>,
  setter: (value: T) => void,
): Target<T> {
  return {
    id,
    initial: accessor(),
    get: () => accessor(),
    set: (v) => setter(v),
  }
}

/** Target persisted as JSON in localStorage (in-memory fallback when unavailable). */
export function localStorageTarget<T>(
  id: string,
  initial: T,
  namespace = '@chronista-club/creo-ui-editor-host',
): Target<T> {
  const key = `${namespace}:target:${id}`
  let fallback = initial

  const read = (): T => {
    if (typeof localStorage === 'undefined') return fallback
    try {
      const raw = localStorage.getItem(key)
      if (raw === null) return fallback
      return JSON.parse(raw) as T
    } catch {
      return fallback
    }
  }

  const write = (v: T): void => {
    fallback = v
    if (typeof localStorage === 'undefined') return
    try {
      localStorage.setItem(key, JSON.stringify(v))
    } catch {
      // ignore
    }
  }

  return {
    id,
    initial,
    get: read,
    set: write,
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
    set: (v) => host.setValue<T>(id, v),
    subscribe: (listener) => host.subscribe<T>(id, listener),
  }
}
