import type { JSX } from '@solidjs/web'
import {
  createContext,
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  omit,
  onCleanup,
  onSettled,
  Show,
  useContext,
} from 'solid-js'
import { type CUDialogOptions, cuDialogAttrs } from './dialog-attrs'

export type { CUDialogAttrs, CUDialogOptions, CUDialogSize, CUDialogVariant } from './dialog-attrs'

export type CUDialogCloseReason = 'escape' | 'backdrop' | 'close-button' | 'programmatic'

interface CUDialogContextValue {
  readonly titleId: string
  readonly bodyId: string
  readonly closeLabel: () => string
  readonly registerTitle: () => () => void
  readonly registerDescription: (enabled: () => boolean) => () => void
  readonly requestClose: (reason: CUDialogCloseReason) => void
}

const CUDialogContext = createContext<CUDialogContextValue | null>(null)

function useCUDialogContext(componentName: string): CUDialogContextValue {
  const ctx = useContext(CUDialogContext)
  if (!ctx) {
    throw new Error(`[creo-ui] <${componentName}> must be used inside <CUDialog>`)
  }
  return ctx
}

function invokeHandler<E extends Event>(handler: unknown, ev: E): void {
  if (typeof handler === 'function') {
    ;(handler as (e: E) => void)(ev)
  } else if (Array.isArray(handler) && typeof handler[0] === 'function') {
    ;(handler[0] as (data: unknown, e: E) => void)(handler[1], ev)
  }
}

export interface CUDialogProps
  extends CUDialogOptions,
    Omit<JSX.DialogHtmlAttributes<HTMLDialogElement>, 'open' | 'title' | 'class'> {
  /** Controlled 時の開閉状態 */
  open?: boolean
  /** Uncontrolled 時の初期開閉状態 (default: `false`) */
  defaultOpen?: boolean
  /** 開閉状態の変化通知（第 2 引数に閉じた要因または `'open'`） */
  onOpenChange?: (open: boolean, reason: CUDialogCloseReason | 'open') => void
  /** 閉じる要求時の簡易コールバック */
  onCloseRequest?: (reason: CUDialogCloseReason) => void
  /** `showModal()` を使う真のモーダルか、インライン表示 (`open` 属性のみ) か (default: `true`) */
  modal?: boolean
  /** `Escape` キーで閉じるか (default: `true`) */
  closeOnEscape?: boolean
  /** `::backdrop` クリックで閉じるか (default: `true`、`modal={true}` 時のみ有効) */
  closeOnBackdropClick?: boolean
  /** 閉じた際に開く前のトリガー要素へフォーカスを戻すか (default: `true`) */
  restoreFocus?: boolean
  /** 宣言的記法: ヘッダタイトル（指定時は `.creo-dialog-header` + `.creo-dialog-title` を自動描画） */
  title?: JSX.Element
  /** 宣言的記法: 本文の説明文（`aria-describedby` と自動結線） */
  description?: JSX.Element
  /** 宣言的記法: フッタアクション群（指定時は `.creo-dialog-footer` を自動描画） */
  footer?: JSX.Element
  /** 宣言的 `title` 使用時に右上の閉じるボタンを出すか (default: `true`) */
  showCloseButton?: boolean
  /** 閉じるボタンの `aria-label` (default: `'閉じる'`) */
  closeLabel?: string
  children?: JSX.Element
}

/**
 * native `<dialog class="creo-dialog">` の SolidJS 2.0 プリミティブ。
 *
 * - `open` と `showModal()` / `close()` の同期、Controlled 時の `Esc` 勝手クローズ防止
 * - `::backdrop` クリック判定（キーボード合成クリックや内部要素クリックを誤爆させない座標ガード付き）
 * - 閉じた際および unmount 時のトリガー要素への自動フォーカス復帰 (`restoreFocus`)
 * - `aria-labelledby` / `aria-describedby` の自動結線（宣言的 props と Compound 子要素の両対応）
 */
export function CUDialog(rawProps: CUDialogProps): JSX.Element {
  const rest = omit(
    rawProps,
    'size',
    'variant',
    'class',
    'open',
    'defaultOpen',
    'onOpenChange',
    'onCloseRequest',
    'modal',
    'closeOnEscape',
    'closeOnBackdropClick',
    'restoreFocus',
    'title',
    'description',
    'footer',
    'showCloseButton',
    'closeLabel',
    'aria-labelledby',
    'aria-describedby',
    'ref',
    'onCancel',
    'onClose',
    'onClick',
    'onKeyDown',
    'children',
  )

  const baseId = createUniqueId()
  const titleId = `${baseId}-title`
  const bodyId = `${baseId}-body`

  let dialogEl: HTMLDialogElement | undefined
  let triggerEl: HTMLElement | null = null
  let closingInternally = false
  let escapeHandledInTick = false

  const [uncontrolledOpen, setUncontrolledOpen] = createSignal<boolean | undefined>(undefined)
  const [titleCount, setTitleCount] = createSignal(0)
  const [descPredicates, setDescPredicates] = createSignal<ReadonlyArray<() => boolean>>([])

  const isOpen = createMemo<boolean>(() => {
    if (rawProps.open !== undefined) return rawProps.open
    const current = uncontrolledOpen()
    if (current !== undefined) return current
    return Boolean(rawProps.defaultOpen)
  })

  const restoreTriggerFocus = (): void => {
    const saved = triggerEl
    triggerEl = null
    if (
      rawProps.restoreFocus !== false &&
      saved &&
      saved.isConnected &&
      typeof saved.focus === 'function'
    ) {
      saved.focus()
    }
  }

  const requestClose = (reason: CUDialogCloseReason): void => {
    if (!isOpen()) return
    rawProps.onCloseRequest?.(reason)
    if (rawProps.open === undefined) {
      setUncontrolledOpen(false)
    }
    rawProps.onOpenChange?.(false, reason)
  }

  createEffect(
    () => ({ open: isOpen(), modal: rawProps.modal !== false }),
    ({ open, modal }) => {
      const el = dialogEl
      if (!el) return
      if (open) {
        if (!el.open) {
          if (
            modal &&
            typeof document !== 'undefined' &&
            document.activeElement instanceof HTMLElement &&
            !el.contains(document.activeElement)
          ) {
            triggerEl = document.activeElement
          }
          if (modal && typeof el.showModal === 'function') {
            try {
              el.showModal()
            } catch {
              el.setAttribute('open', '')
            }
          } else if (!modal && typeof el.show === 'function') {
            el.show()
          } else {
            el.setAttribute('open', '')
          }
        }
      } else {
        if (el.open) {
          closingInternally = true
          try {
            if (typeof el.close === 'function') {
              el.close()
            } else {
              el.removeAttribute('open')
            }
          } finally {
            closingInternally = false
          }
        }
        restoreTriggerFocus()
      }
    },
  )

  onCleanup(() => {
    if (dialogEl?.open) {
      closingInternally = true
      try {
        if (typeof dialogEl.close === 'function') {
          dialogEl.close()
        } else {
          dialogEl.removeAttribute('open')
        }
      } finally {
        closingInternally = false
      }
    }
    restoreTriggerFocus()
  })

  const handleEscapeRequest = (): void => {
    if (escapeHandledInTick || !isOpen()) return
    escapeHandledInTick = true
    queueMicrotask(() => {
      escapeHandledInTick = false
    })
    if (rawProps.closeOnEscape !== false) {
      requestClose('escape')
    }
  }

  const handleCancel = (ev: Event): void => {
    invokeHandler(rawProps.onCancel, ev)
    if (ev.defaultPrevented) return
    // Controlled state と DOM <dialog>.open の乖離を防ぐため常に native 即時 close を止め state 経由で閉じる
    ev.preventDefault()
    handleEscapeRequest()
  }

  const handleKeyDown = (ev: KeyboardEvent): void => {
    invokeHandler(rawProps.onKeyDown, ev)
    if (ev.defaultPrevented) return
    if (ev.key === 'Escape' && isOpen()) {
      ev.preventDefault()
      ev.stopPropagation()
      handleEscapeRequest()
    }
  }

  const handleNativeClose = (ev: Event): void => {
    invokeHandler(rawProps.onClose, ev)
    if (!closingInternally && isOpen()) {
      requestClose('programmatic')
      restoreTriggerFocus()
    }
  }

  const handleClick = (ev: MouseEvent): void => {
    invokeHandler(rawProps.onClick, ev)
    if (ev.defaultPrevented) return
    if (rawProps.modal === false || rawProps.closeOnBackdropClick === false) return
    if (!dialogEl || ev.target !== dialogEl || !isOpen()) return

    const rect = dialogEl.getBoundingClientRect()
    if (rect.width > 0 && rect.height > 0) {
      // キーボード Enter 等による detail === 0 の合成 click は backdrop クリックとみなさない
      if (ev.detail === 0) return
      const outside =
        ev.clientX < rect.left ||
        ev.clientX > rect.right ||
        ev.clientY < rect.top ||
        ev.clientY > rect.bottom
      if (!outside) return
    }
    requestClose('backdrop')
  }

  const setRefs = (el: HTMLDialogElement): void => {
    dialogEl = el
    const userRef = rawProps.ref
    if (typeof userRef === 'function') {
      userRef(el)
    }
  }

  const attrs = createMemo(() => cuDialogAttrs(rawProps))
  const resolvedLabelledBy = createMemo<string | false | undefined>(() => {
    if (rawProps['aria-labelledby'] !== undefined) return rawProps['aria-labelledby']
    return titleCount() > 0 || rawProps.title !== undefined ? titleId : undefined
  })
  const resolvedDescribedBy = createMemo<string | false | undefined>(() => {
    if (rawProps['aria-describedby'] !== undefined) return rawProps['aria-describedby']
    const hasCompoundDesc = descPredicates().some((fn) => fn())
    return hasCompoundDesc || rawProps.description !== undefined ? bodyId : undefined
  })

  const ctx: CUDialogContextValue = {
    titleId,
    bodyId,
    closeLabel: () => rawProps.closeLabel ?? '閉じる',
    registerTitle: () => {
      setTitleCount((n) => n + 1)
      return () => setTitleCount((n) => Math.max(0, n - 1))
    },
    registerDescription: (enabled) => {
      setDescPredicates((prev) => [...prev, enabled])
      return () => setDescPredicates((prev) => prev.filter((item) => item !== enabled))
    },
    requestClose,
  }

  const useDeclarativeLayout = createMemo(
    () =>
      rawProps.title !== undefined ||
      rawProps.description !== undefined ||
      rawProps.footer !== undefined,
  )

  return (
    <CUDialogContext value={ctx}>
      <dialog
        ref={setRefs}
        class={attrs().class}
        data-size={attrs()['data-size']}
        data-variant={attrs()['data-variant']}
        aria-labelledby={resolvedLabelledBy()}
        aria-describedby={resolvedDescribedBy()}
        onCancel={handleCancel}
        onClose={handleNativeClose}
        onKeyDown={handleKeyDown}
        onClick={handleClick}
        {...rest}
      >
        <Show when={useDeclarativeLayout()} fallback={rawProps.children}>
          <Show when={rawProps.title !== undefined}>
            <CUDialogHeader>
              <CUDialogTitle>{rawProps.title}</CUDialogTitle>
              <Show when={rawProps.showCloseButton !== false}>
                <CUDialogClose />
              </Show>
            </CUDialogHeader>
          </Show>
          <Show when={rawProps.description !== undefined || rawProps.children !== undefined}>
            <CUDialogBody describe={rawProps.description !== undefined}>
              <Show when={rawProps.description !== undefined}>
                <p>{rawProps.description}</p>
              </Show>
              {rawProps.children}
            </CUDialogBody>
          </Show>
          <Show when={rawProps.footer !== undefined}>
            <CUDialogFooter>{rawProps.footer}</CUDialogFooter>
          </Show>
        </Show>
      </dialog>
    </CUDialogContext>
  )
}

export interface CUDialogHeaderProps extends JSX.HTMLAttributes<HTMLElement> {
  children?: JSX.Element
}

export function CUDialogHeader(rawProps: CUDialogHeaderProps): JSX.Element {
  const rest = omit(rawProps, 'class', 'children')
  return (
    <header
      class={rawProps.class ? `creo-dialog-header ${rawProps.class}` : 'creo-dialog-header'}
      {...rest}
    >
      {rawProps.children}
    </header>
  )
}

export interface CUDialogTitleProps extends JSX.HTMLAttributes<HTMLHeadingElement> {
  children?: JSX.Element
}

export function CUDialogTitle(rawProps: CUDialogTitleProps): JSX.Element {
  const ctx = useCUDialogContext('CUDialogTitle')
  const rest = omit(rawProps, 'class', 'id', 'children')

  onSettled(() => ctx.registerTitle())

  return (
    <h2
      id={rawProps.id ?? ctx.titleId}
      class={rawProps.class ? `creo-dialog-title ${rawProps.class}` : 'creo-dialog-title'}
      {...rest}
    >
      {rawProps.children}
    </h2>
  )
}

export interface CUDialogBodyProps extends JSX.HTMLAttributes<HTMLDivElement> {
  /** `true` の場合、親 `<dialog>` の `aria-describedby` とこの本文要素を自動結線する */
  describe?: boolean
  children?: JSX.Element
}

export function CUDialogBody(rawProps: CUDialogBodyProps): JSX.Element {
  const ctx = useCUDialogContext('CUDialogBody')
  const rest = omit(rawProps, 'describe', 'class', 'id', 'children')

  onSettled(() => ctx.registerDescription(() => Boolean(rawProps.describe)))

  return (
    <div
      id={rawProps.id ?? (rawProps.describe ? ctx.bodyId : undefined)}
      class={rawProps.class ? `creo-dialog-body ${rawProps.class}` : 'creo-dialog-body'}
      {...rest}
    >
      {rawProps.children}
    </div>
  )
}

export interface CUDialogFooterProps extends JSX.HTMLAttributes<HTMLElement> {
  children?: JSX.Element
}

export function CUDialogFooter(rawProps: CUDialogFooterProps): JSX.Element {
  const rest = omit(rawProps, 'class', 'children')
  return (
    <footer
      class={rawProps.class ? `creo-dialog-footer ${rawProps.class}` : 'creo-dialog-footer'}
      {...rest}
    >
      {rawProps.children}
    </footer>
  )
}

export interface CUDialogCloseProps extends JSX.ButtonHTMLAttributes<HTMLButtonElement> {
  children?: JSX.Element
}

/** ダイアログ右上の閉じるアイコンボタン（`.creo-dialog-close`）。クリックで `requestClose('close-button')` を発火する。 */
export function CUDialogClose(rawProps: CUDialogCloseProps): JSX.Element {
  const ctx = useCUDialogContext('CUDialogClose')
  const rest = omit(rawProps, 'class', 'aria-label', 'onClick', 'children')

  const handleClick = (ev: MouseEvent): void => {
    invokeHandler(rawProps.onClick, ev)
    if (!ev.defaultPrevented) {
      ctx.requestClose('close-button')
    }
  }

  return (
    <button
      type="button"
      class={rawProps.class ? `creo-dialog-close ${rawProps.class}` : 'creo-dialog-close'}
      aria-label={rawProps['aria-label'] ?? ctx.closeLabel()}
      onClick={handleClick}
      {...rest}
    >
      <Show when={rawProps.children !== undefined} fallback={<span aria-hidden="true">✕</span>}>
        {rawProps.children}
      </Show>
    </button>
  )
}
