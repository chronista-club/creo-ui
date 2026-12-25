import { Dynamic, type JSX, type ValidComponent } from '@solidjs/web'
import { type Component, createMemo, omit } from 'solid-js'
import { type CUButtonOptions, cuButtonAttrs } from './button-attrs'

export type { CUButtonSize, CUButtonVariant } from './button-attrs'

export interface CUButtonOwnProps extends CUButtonOptions {
  /** 描画 component 差し替え (例: `as={A}`)。未指定時は `href` 有無で `<a>` / `<button>` を自動選択 */
  as?: ValidComponent
  /** link button (`<a class="creo-btn">`)。`as` 未指定時のみ有効 */
  href?: string
  /** `<button>` 時の type (default: `'button'`)。button 以外では無視 */
  type?: 'button' | 'submit' | 'reset'
  /** 非活性状態。native `<button>` だけでなく `href` / `as` でもクリック・Enter/Space 発火を抑止 */
  disabled?: boolean
  children?: JSX.Element
}

type PropsOf<T extends ValidComponent> = T extends keyof JSX.IntrinsicElements
  ? JSX.IntrinsicElements[T]
  : T extends Component<infer P>
    ? P
    : Record<string, unknown>

export type CUButtonProps<T extends ValidComponent = 'button'> = CUButtonOwnProps &
  Omit<PropsOf<T>, keyof CUButtonOwnProps>

function invokeHandler<E extends Event>(handler: unknown, ev: E): void {
  if (typeof handler === 'function') {
    ;(handler as (e: E) => void)(ev)
  } else if (Array.isArray(handler) && typeof handler[0] === 'function') {
    ;(handler[0] as (data: unknown, e: E) => void)(handler[1], ev)
  }
}

/**
 * `.creo-btn` (`data-variant` / `data-size` / `data-loading`) の SolidJS primitive。
 * 描画先は `as` > `href` (`<a>`) > `<button type="button">` の優先で解決。
 * `disabled` / `loading` 時は native `<button>` に `disabled`、link / polymorphic には
 * `aria-disabled="true"`・`tabindex={-1}`・クリックおよび Enter/Space 発火ガードを適用する。
 */
export interface CUButtonComponent {
  <T extends ValidComponent>(props: CUButtonProps<T> & { as: T }): JSX.Element
  (props: CUButtonProps<'a'> & { as?: undefined; href: string }): JSX.Element
  (props: CUButtonProps<'button'> & { as?: undefined; href?: undefined }): JSX.Element
}

function cuButtonImpl(
  rawProps: CUButtonOwnProps & {
    tabindex?: unknown
    onClick?: unknown
    onKeyDown?: unknown
  },
): JSX.Element {
  const rest = omit(
    rawProps,
    'variant',
    'size',
    'pressed',
    'loading',
    'class',
    'as',
    'href',
    'type',
    'disabled',
    'tabindex',
    'onClick',
    'onKeyDown',
    'children',
  )

  const attrs = createMemo(() => cuButtonAttrs(rawProps))
  const isNativeButton = () => rawProps.as == null && rawProps.href == null
  const isImplicitAnchor = () => rawProps.as == null && rawProps.href != null
  const component = (): ValidComponent => rawProps.as ?? (rawProps.href != null ? 'a' : 'button')
  const inert = () => rawProps.disabled === true || rawProps.loading === true

  const resolvedTabIndex = (): number | string | undefined => {
    const explicit = rawProps.tabindex
    if (typeof explicit === 'number' || typeof explicit === 'string') return explicit
    return !isNativeButton() && inert() ? -1 : undefined
  }

  const handleClick = (ev: MouseEvent): void => {
    if (inert()) {
      ev.preventDefault()
      ev.stopImmediatePropagation()
      return
    }
    invokeHandler(rawProps.onClick, ev)
  }

  const handleKeyDown = (ev: KeyboardEvent): void => {
    if (!isNativeButton() && inert() && (ev.key === 'Enter' || ev.key === ' ')) {
      ev.preventDefault()
      ev.stopImmediatePropagation()
      return
    }
    invokeHandler(rawProps.onKeyDown, ev)
  }

  return (
    <Dynamic
      component={component()}
      class={attrs().class}
      data-variant={attrs()['data-variant']}
      data-size={attrs()['data-size']}
      data-loading={attrs()['data-loading']}
      aria-pressed={attrs()['aria-pressed']}
      aria-busy={attrs()['aria-busy']}
      href={isImplicitAnchor() && inert() ? undefined : rawProps.href}
      type={isNativeButton() ? (rawProps.type ?? 'button') : undefined}
      disabled={isNativeButton() ? inert() : undefined}
      aria-disabled={!isNativeButton() && inert() ? 'true' : undefined}
      tabindex={resolvedTabIndex()}
      onClick={handleClick}
      onKeyDown={handleKeyDown}
      {...rest}
    >
      {rawProps.children}
    </Dynamic>
  )
}

export const CUButton = cuButtonImpl as CUButtonComponent
