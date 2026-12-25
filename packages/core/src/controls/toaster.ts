import type { JSX } from '@solidjs/web'
import { type Accessor, createSignal } from 'solid-js'

export type CUToastVariant = 'neutral' | 'info' | 'success' | 'warning' | 'error'
export type CUToastPlacement =
  | 'top-right'
  | 'top-left'
  | 'top-center'
  | 'bottom-right'
  | 'bottom-left'
  | 'bottom-center'

export interface CUToastInput {
  /** 省略時は一意 ID を自動採番。既存 ID を指定するとそのトーストを in-place 更新する */
  readonly id?: string
  /** semantic バリアント (default: `'neutral'`) */
  readonly variant?: CUToastVariant
  /** 太字タイトル (`<strong>`) */
  readonly title?: JSX.Element
  /** 補足メッセージ (`<span>`) */
  readonly description?: JSX.Element
  /** カスタムアイコン（`false` でアイコン非表示、省略時はバリアント既定アイコン） */
  readonly icon?: JSX.Element | false
  /** インラインアクション要素（「元に戻す」ボタン等） */
  readonly action?: JSX.Element
  /** 閉じるボタンを表示するか (default: `true`) */
  readonly closable?: boolean
  /** 自動消去までのミリ秒 (`0` または `null` で自動消去なし、省略時は toaster の `defaultDuration`) */
  readonly duration?: number | null
  /** 消去時（自動・手動とも）のコールバック */
  readonly onDismiss?: (id: string) => void
}

export interface CUToastRecord {
  readonly id: string
  readonly variant: CUToastVariant
  readonly title?: JSX.Element
  readonly description?: JSX.Element
  readonly icon?: JSX.Element | false
  readonly action?: JSX.Element
  readonly closable: boolean
  readonly duration: number | null
  readonly onDismiss?: (id: string) => void
}

export interface CUToasterOptions {
  /** 既定の自動消去ミリ秒 (default: `4000`、`0` または `null` で自動消去無効) */
  readonly defaultDuration?: number | null
  /** 同時表示上限（超過時は最も古いトーストから退去、default: `5`） */
  readonly maxToasts?: number
}

export type CUToastShorthandOptions = Omit<CUToastInput, 'variant' | 'description'> & {
  readonly description?: JSX.Element
}

export interface CUToaster {
  /** 現在表示中のトースト一覧（古い順→新しい順） */
  readonly toasts: Accessor<readonly CUToastRecord[]>
  /** トーストを追加（または同一 `id` を更新）し、`id` を返す */
  readonly push: (input: CUToastInput) => string
  readonly info: (message: JSX.Element, opts?: CUToastShorthandOptions) => string
  readonly success: (message: JSX.Element, opts?: CUToastShorthandOptions) => string
  readonly warning: (message: JSX.Element, opts?: CUToastShorthandOptions) => string
  readonly error: (message: JSX.Element, opts?: CUToastShorthandOptions) => string
  /** 指定 ID のトーストを即座に閉じる */
  readonly dismiss: (id: string) => void
  /** 全トーストをクリアする */
  readonly clear: () => void
  /** ホバー・フォーカス中に指定 ID の自動消去タイマーを一時停止する */
  readonly pause: (id: string) => void
  /** ホバー・フォーカス解除時に残り時間で自動消去タイマーを再開する */
  readonly resume: (id: string) => void
  /** 全タイマーを破棄する（リストは変更しない） */
  readonly dispose: () => void
}

interface TimerState {
  handle: ReturnType<typeof setTimeout> | null
  remainingMs: number
  startedAt: number
  pausedCount: number
}

/**
 * `<CUToastRegion>` と組み合わせて使うリアクティブなトースト状態・タイマー管理ストア。
 * Solid コンポーネント外（API クライアントやイベントバス）からも生成・呼び出し可能。
 */
export function createToaster(options?: CUToasterOptions): CUToaster {
  const defaultDuration = options?.defaultDuration === undefined ? 4000 : options.defaultDuration
  const maxToasts = Math.max(1, options?.maxToasts ?? 5)

  let currentToasts: readonly CUToastRecord[] = []
  const [toastsSig, setToastsSig] = createSignal<readonly CUToastRecord[]>(currentToasts, {
    ownedWrite: true,
  })
  const toasts = (): readonly CUToastRecord[] => {
    toastsSig()
    return currentToasts
  }
  const updateToasts = (
    updater:
      | readonly CUToastRecord[]
      | ((prev: readonly CUToastRecord[]) => readonly CUToastRecord[]),
  ): void => {
    currentToasts = typeof updater === 'function' ? updater(currentToasts) : updater
    setToastsSig(currentToasts)
  }
  const timers = new Map<string, TimerState>()
  let seq = 0

  const clearTimer = (id: string): void => {
    const entry = timers.get(id)
    if (!entry) return
    if (entry.handle !== null) {
      clearTimeout(entry.handle)
      entry.handle = null
    }
    timers.delete(id)
  }

  const armTimer = (id: string, durationMs: number | null): void => {
    clearTimer(id)
    if (durationMs === null || durationMs <= 0 || !Number.isFinite(durationMs)) return
    const now = Date.now()
    const state: TimerState = {
      handle: setTimeout(() => {
        dismiss(id)
      }, durationMs),
      remainingMs: durationMs,
      startedAt: now,
      pausedCount: 0,
    }
    timers.set(id, state)
  }

  const dismiss = (id: string): void => {
    clearTimer(id)
    let removed: CUToastRecord | undefined
    updateToasts((prev) => {
      const target = prev.find((t) => t.id === id)
      if (!target) return prev
      removed = target
      return prev.filter((t) => t.id !== id)
    })
    removed?.onDismiss?.(id)
  }

  const push = (input: CUToastInput): string => {
    const id = input.id ?? `creo-toast-${++seq}`
    const resolvedDuration =
      input.duration === undefined
        ? defaultDuration
        : input.duration !== null && input.duration > 0 && Number.isFinite(input.duration)
          ? input.duration
          : null

    const record: CUToastRecord = {
      id,
      variant: input.variant ?? 'neutral',
      title: input.title,
      description: input.description,
      icon: input.icon,
      action: input.action,
      closable: input.closable ?? true,
      duration: resolvedDuration,
      onDismiss: input.onDismiss,
    }

    const evicted: CUToastRecord[] = []
    updateToasts((prev) => {
      const existingIdx = prev.findIndex((t) => t.id === id)
      if (existingIdx >= 0) {
        const next = prev.slice()
        next[existingIdx] = record
        return next
      }
      const next = [...prev, record]
      while (next.length > maxToasts) {
        const oldest = next.shift()
        if (oldest) {
          clearTimer(oldest.id)
          evicted.push(oldest)
        }
      }
      return next
    })

    for (const old of evicted) {
      old.onDismiss?.(old.id)
    }

    armTimer(id, resolvedDuration)
    return id
  }

  const pause = (id: string): void => {
    const entry = timers.get(id)
    if (!entry) return
    entry.pausedCount += 1
    if (entry.pausedCount === 1 && entry.handle !== null) {
      clearTimeout(entry.handle)
      entry.handle = null
      const elapsed = Math.max(0, Date.now() - entry.startedAt)
      entry.remainingMs = Math.max(1, entry.remainingMs - elapsed)
    }
  }

  const resume = (id: string): void => {
    const entry = timers.get(id)
    if (!entry || entry.pausedCount <= 0) return
    entry.pausedCount -= 1
    if (entry.pausedCount === 0 && entry.handle === null) {
      entry.startedAt = Date.now()
      entry.handle = setTimeout(() => {
        dismiss(id)
      }, entry.remainingMs)
    }
  }

  const clear = (): void => {
    for (const id of Array.from(timers.keys())) {
      clearTimer(id)
    }
    const snapshot = currentToasts
    updateToasts([])
    for (const item of snapshot) {
      item.onDismiss?.(item.id)
    }
  }

  const dispose = (): void => {
    for (const id of Array.from(timers.keys())) {
      clearTimer(id)
    }
  }

  const makeShorthand =
    (variant: CUToastVariant) =>
    (message: JSX.Element, opts?: CUToastShorthandOptions): string =>
      push({
        ...opts,
        variant,
        title: opts?.description !== undefined ? (opts.title ?? message) : opts?.title,
        description: opts?.description !== undefined ? opts.description : message,
      })

  return {
    toasts,
    push,
    info: makeShorthand('info'),
    success: makeShorthand('success'),
    warning: makeShorthand('warning'),
    error: makeShorthand('error'),
    dismiss,
    clear,
    pause,
    resume,
    dispose,
  }
}
