import type { Accessor } from 'solid-js'
import { createSignal, onCleanup } from 'solid-js'
import type { Control } from './control'
import { useEditorHost } from './provider'
import type { Target } from './target'
import type {
  EditorField,
  EditorFieldConstraints,
  EditorFieldType,
  EditorHost,
  EditorPersistence,
  EditorRole,
  EditorScope,
  EditorSemantic,
} from './types'

export interface Placement {
  label: string
  semantic: EditorSemantic
  /** Edit target scope (defaults to `'instance'`). */
  scope?: EditorScope
  group?: string
  order?: number
  role?: EditorRole
  persistence?: EditorPersistence
}

export interface BindOptions<T> {
  target: Target<T>
  control: Control<T>
  placement: Placement
  /** Explicit host when called outside `EditorHostProvider` render context. */
  host?: EditorHost
}

// biome-ignore lint/suspicious/noExplicitAny: default any で multi-type 配列 (複数 binder を Binder[] で扱う) を許容
export interface Binder<T = any> extends Accessor<T> {
  set(value: T): void
  readonly id: string
  readonly target: Target<T>
  readonly control: Control<T>
  readonly placement: Placement
  /** Ref callback setting `el.dataset.editorFields` to this binder's id. */
  selectable(): (el: HTMLElement) => void
}

function controlKindToFieldType(kind: Control['kind']): EditorFieldType {
  return kind as EditorFieldType
}

function controlToConstraints(control: Control): EditorFieldConstraints | undefined {
  if (control.kind === 'number') {
    const { min, max, step, unit } = control
    if (min === undefined && max === undefined && step === undefined && unit === undefined) {
      return undefined
    }
    return { min, max, step, unit }
  }
  if (control.kind === 'select') {
    return { options: control.options }
  }
  return undefined
}

/** Bind a Target and Control into a reactive Accessor registered with `EditorHost`. */
export function bind<T>(opts: BindOptions<T>): Binder<T> {
  const host = opts.host ?? useEditorHost()
  const { target, control, placement } = opts

  const initialValue = ((): T => {
    try {
      return target.get()
    } catch (err) {
      host.reportIssue({
        kind: 'target-read-failed',
        fieldId: target.id,
        message: err instanceof Error ? err.message : String(err),
        resolvedValue: target.initial,
        cause: err,
      })
      return target.initial
    }
  })()

  let currentVal: T = initialValue
  const [sig, setSig] = createSignal<T>(() => initialValue, { ownedWrite: true })
  const updateSig = (v: T): void => {
    currentVal = v
    setSig(() => v)
  }

  let syncingFromHost = false
  let syncingFromTarget = false

  const field: EditorField<T> = {
    id: target.id,
    label: placement.label,
    type: controlKindToFieldType(control.kind),
    semantic: placement.semantic,
    scope: placement.scope,
    group: placement.group,
    order: placement.order,
    role: placement.role,
    persistence: placement.persistence,
    initial: initialValue,
    constraints: controlToConstraints(control),
    apply: (v: T) => {
      if (!syncingFromTarget) {
        syncingFromHost = true
        try {
          target.set(v)
        } finally {
          syncingFromHost = false
        }
      }
      updateSig(v)
    },
  }

  const unregister = host.register([field])

  let unsubTarget: (() => void) | undefined
  if (target.subscribe) {
    unsubTarget = target.subscribe((incoming) => {
      if (syncingFromHost) return
      if (Object.is(incoming, host.getValue<T>(target.id))) {
        updateSig(incoming)
        return
      }
      syncingFromTarget = true
      try {
        const res = host.setValue<T>(target.id, incoming)
        if (res.ok && res.value !== undefined && !Object.is(res.value, incoming)) {
          // Host clamped the app-originated value; sync clamped value back to target without echo.
          syncingFromHost = true
          try {
            target.set(res.value)
          } catch {
            // ignore secondary clamp write-back error
          } finally {
            syncingFromHost = false
          }
        } else if (!res.ok && res.value !== undefined) {
          updateSig(res.value as T)
        }
      } finally {
        syncingFromTarget = false
      }
    })
  }

  onCleanup(() => {
    unsubTarget?.()
    unregister()
  })

  const binder = (() => {
    sig()
    return currentVal
  }) as unknown as Binder<T>
  binder.set = (v: T): void => {
    host.setValue<T>(target.id, v)
  }
  Object.defineProperty(binder, 'id', { value: target.id, enumerable: true })
  Object.defineProperty(binder, 'target', { value: target, enumerable: true })
  Object.defineProperty(binder, 'control', { value: control, enumerable: true })
  Object.defineProperty(binder, 'placement', { value: placement, enumerable: true })
  binder.selectable = () => (el: HTMLElement) => {
    el.dataset.editorFields = target.id
  }

  return binder
}
