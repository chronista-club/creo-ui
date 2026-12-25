import { type JSX, Portal } from '@solidjs/web'
import { createMemo, For, omit, onCleanup, Show } from 'solid-js'
import type { CUToaster, CUToastPlacement, CUToastRecord, CUToastVariant } from './toaster'

const DEFAULT_TOAST_ICONS: Record<CUToastVariant, string> = {
  neutral: '•',
  info: 'ℹ',
  success: '✓',
  warning: '⚠',
  error: '✕',
}

export function cuToastRole(variant: CUToastVariant | undefined): 'status' | 'alert' {
  return variant === 'warning' || variant === 'error' ? 'alert' : 'status'
}

export interface CUToastProps extends Omit<JSX.HTMLAttributes<HTMLDivElement>, 'title' | 'class'> {
  /** semantic バリアント (default: `'neutral'`) */
  variant?: CUToastVariant
  /** 太字見出し (`<strong>`) */
  title?: JSX.Element
  /** 補足説明 (`<span>`) */
  description?: JSX.Element
  /** カスタムアイコン（`false` で非表示、省略時はバリアント既定アイコン） */
  icon?: JSX.Element | false
  /** インラインアクション要素 */
  action?: JSX.Element
  /** 閉じるボタンを表示するか (default: `true` if `onClose` given or explicit `true`) */
  closable?: boolean
  /** 閉じるボタンの `aria-label` (default: `'閉じる'`) */
  closeLabel?: string
  /** 閉じるボタン押下時のコールバック */
  onClose?: () => void
  /** `.creo-toast` の後ろに連結する追加 class */
  class?: string
  children?: JSX.Element
}

/**
 * 単体の `.creo-toast` 要素。
 * severity に応じて `role="status"` (`neutral`/`info`/`success`) と `role="alert"` (`warning`/`error`) を自動選択する。
 */
export function CUToast(rawProps: CUToastProps): JSX.Element {
  const rest = omit(
    rawProps,
    'variant',
    'title',
    'description',
    'icon',
    'action',
    'closable',
    'closeLabel',
    'onClose',
    'role',
    'class',
    'children',
  )

  const variant = createMemo<CUToastVariant>(() => rawProps.variant ?? 'neutral')
  const showIcon = createMemo(() => rawProps.icon !== false)
  const resolvedIcon = createMemo<JSX.Element>(() =>
    rawProps.icon !== undefined && rawProps.icon !== false
      ? rawProps.icon
      : DEFAULT_TOAST_ICONS[variant()],
  )
  const showClose = createMemo(() => rawProps.closable ?? rawProps.onClose !== undefined)

  return (
    <div
      class={rawProps.class ? `creo-toast ${rawProps.class}` : 'creo-toast'}
      data-variant={variant() === 'neutral' ? undefined : variant()}
      role={rawProps.role ?? cuToastRole(variant())}
      {...rest}
    >
      <Show when={showIcon()}>
        <span class="creo-toast-icon" aria-hidden="true">
          {resolvedIcon()}
        </span>
      </Show>
      <div class="creo-toast-content">
        <Show when={rawProps.title !== undefined}>
          <strong>{rawProps.title}</strong>
        </Show>
        <Show when={rawProps.description !== undefined}>
          <span>{rawProps.description}</span>
        </Show>
        {rawProps.children}
      </div>
      <Show when={rawProps.action !== undefined}>
        <div class="creo-toast-actions">{rawProps.action}</div>
      </Show>
      <Show when={showClose()}>
        <button
          type="button"
          class="creo-toast-close"
          aria-label={rawProps.closeLabel ?? '閉じる'}
          onClick={() => rawProps.onClose?.()}
        >
          ✕
        </button>
      </Show>
    </div>
  )
}

export interface CUToastRegionProps extends Omit<JSX.HTMLAttributes<HTMLElement>, 'class'> {
  /** `createToaster()` で作成した toaster インスタンス */
  toaster: CUToaster
  /** 画面端の配置 (default: `'top-right'`) */
  placement?: CUToastPlacement
  /** `document.body` (または `mount`) へ Portal 描画するか (default: `true`) */
  portal?: boolean
  /** `portal={true}` 時のマウント先要素（省略時は `document.body`） */
  mount?: Element | ShadowRoot
  /** 閉じるボタンの共通 `aria-label` (default: `'閉じる'`) */
  closeLabel?: string
  /** unmount 時に toaster の保留中タイマーも破棄するか (default: `false`) */
  disposeOnUnmount?: boolean
  /** `.creo-toast-region` の後ろに連結する追加 class */
  class?: string
}

function sameStringArray(a: readonly string[], b: readonly string[]): boolean {
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false
  }
  return true
}

/**
 * `.creo-toast-region` コンテナ。
 * `toast.id` 基準で DOM を維持し、各トーストへのホバー／キーボードフォーカス中は自動消去タイマーを一時停止する。
 */
export function CUToastRegion(rawProps: CUToastRegionProps): JSX.Element {
  const rest = omit(
    rawProps,
    'toaster',
    'placement',
    'portal',
    'mount',
    'closeLabel',
    'disposeOnUnmount',
    'aria-label',
    'class',
    'children',
  )

  onCleanup(() => {
    if (rawProps.disposeOnUnmount) {
      rawProps.toaster.dispose()
    }
  })

  const recordsById = createMemo(() => {
    const map = new Map<string, CUToastRecord>()
    for (const item of rawProps.toaster.toasts()) {
      map.set(item.id, item)
    }
    return map
  })

  const toastIDs = createMemo<readonly string[]>(() => Array.from(recordsById().keys()), {
    equals: sameStringArray,
  })

  const renderRegion = (): JSX.Element => (
    <section
      aria-label={rawProps['aria-label'] ?? '通知'}
      class={rawProps.class ? `creo-toast-region ${rawProps.class}` : 'creo-toast-region'}
      data-placement={
        rawProps.placement === undefined || rawProps.placement === 'top-right'
          ? undefined
          : rawProps.placement
      }
      {...rest}
    >
      <For each={toastIDs()}>
        {(id) => {
          const item = () => recordsById().get(id)
          let hovered = false
          let focused = false

          onCleanup(() => {
            if (hovered) rawProps.toaster.resume(id)
            if (focused) rawProps.toaster.resume(id)
          })

          const handlePointerEnter = (): void => {
            if (!hovered) {
              hovered = true
              rawProps.toaster.pause(id)
            }
          }

          const handlePointerLeave = (): void => {
            if (hovered) {
              hovered = false
              rawProps.toaster.resume(id)
            }
          }

          const handleFocusIn = (): void => {
            if (!focused) {
              focused = true
              rawProps.toaster.pause(id)
            }
          }

          const handleFocusOut = (ev: FocusEvent): void => {
            const currentEl = ev.currentTarget
            const nextTarget = ev.relatedTarget
            if (
              currentEl instanceof Node &&
              nextTarget instanceof Node &&
              currentEl.contains(nextTarget)
            ) {
              return
            }
            if (focused) {
              focused = false
              rawProps.toaster.resume(id)
            }
          }

          return (
            <CUToast
              variant={item()?.variant}
              title={item()?.title}
              description={item()?.description}
              icon={item()?.icon}
              action={item()?.action}
              closable={item()?.closable}
              closeLabel={rawProps.closeLabel}
              onClose={() => rawProps.toaster.dismiss(id)}
              onPointerEnter={handlePointerEnter}
              onPointerLeave={handlePointerLeave}
              onFocusIn={handleFocusIn}
              onFocusOut={handleFocusOut}
            />
          )
        }}
      </For>
    </section>
  )

  return (
    <Show
      when={rawProps.portal !== false && typeof document !== 'undefined'}
      fallback={renderRegion()}
    >
      <Portal mount={rawProps.mount}>{renderRegion()}</Portal>
    </Show>
  )
}
