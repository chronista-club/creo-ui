import { Dynamic, type JSX, type ValidComponent } from '@solidjs/web'
import { type Component, createMemo, omit } from 'solid-js'
import { type CUButtonOptions, cuButtonAttrs } from './button-attrs'

export type { CUButtonSize, CUButtonVariant } from './button-attrs'

export interface CUButtonProps
  extends CUButtonOptions,
    Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, 'class' | 'type'> {
  /** 描画 component 差し替え (例: `as={A}`)。未指定時は `href` 有無で `<a>` / `<button>` を自動選択 */
  as?: ValidComponent
  /** link button (`<a class="creo-btn">`)。`as` 未指定時のみ有効 */
  href?: string
  /** `<button>` 時の type (default: `'button'`)。button 以外では無視 */
  type?: 'button' | 'submit' | 'reset'
  children?: JSX.Element
}

/**
 * `.creo-btn` (`data-variant` / `data-size` / `data-loading`) の SolidJS primitive。
 * 描画先は `as` > `href` (`<a>`) > `<button type="button">` の優先で解決。
 * `loading` 時は native `<button>` に `disabled`、polymorphic/link に `aria-disabled` を付与。
 */
export const CUButton: Component<CUButtonProps> = (props) => {
  const rest = omit(
    props,
    'variant',
    'size',
    'pressed',
    'loading',
    'class',
    'as',
    'href',
    'type',
    'disabled',
    'children',
  )

  const attrs = createMemo(() => cuButtonAttrs(props))
  const isNativeButton = () => props.as == null && props.href == null
  const component = (): ValidComponent => props.as ?? (props.href != null ? 'a' : 'button')
  const inert = () => props.disabled === true || props.loading === true

  return (
    <Dynamic
      component={component()}
      class={attrs().class}
      data-variant={attrs()['data-variant']}
      data-size={attrs()['data-size']}
      data-loading={attrs()['data-loading']}
      aria-pressed={attrs()['aria-pressed']}
      aria-busy={attrs()['aria-busy']}
      href={props.href}
      type={isNativeButton() ? (props.type ?? 'button') : undefined}
      disabled={isNativeButton() ? inert() : undefined}
      aria-disabled={!isNativeButton() && inert() ? 'true' : undefined}
      {...rest}
    >
      {props.children}
    </Dynamic>
  )
}
