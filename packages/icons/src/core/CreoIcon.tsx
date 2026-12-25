// Side-effect import registers the <iconify-icon> custom element; without it browsers treat the tag as inert.
import './registerSharedIcons'

import type { JSX } from '@solidjs/web'
import { type Component, omit } from 'solid-js'
import type { IconName } from './types'

declare module '@solidjs/web' {
  namespace JSX {
    interface IntrinsicElements {
      'iconify-icon': {
        icon: string
        width?: number | string
        height?: number | string
        flip?: 'horizontal' | 'vertical' | 'both'
        rotate?: number | string
        inline?: boolean
        mode?: 'mask' | 'background' | 'svg'
        style?: JSX.CSSProperties | string
        class?: string
        title?: string
      } & Omit<JSX.HTMLAttributes<HTMLElement>, 'children' | 'style' | 'title'>
    }
  }
}

export interface CreoIconProps
  extends Omit<JSX.HTMLAttributes<HTMLElement>, 'children' | 'color' | 'style' | 'title'> {
  name: IconName
  size?: number | string
  color?: string
  class?: string
  style?: JSX.CSSProperties | string
  rotate?: 0 | 90 | 180 | 270
  flip?: 'horizontal' | 'vertical' | 'both'
  title?: string
}

/**
 * Renders `<iconify-icon>` defaulting to `1em` size and `currentColor`.
 * Decorative by default (`aria-hidden="true"` when no `aria-label`, `aria-labelledby`, or `title` is given);
 * sets `role="img"` automatically when an accessible name is supplied unless overridden.
 */
export const CreoIcon: Component<CreoIconProps> = (props) => {
  const rest = omit(
    props,
    'name',
    'size',
    'color',
    'class',
    'style',
    'rotate',
    'flip',
    'title',
    'aria-hidden',
    'role',
  )

  const styleObj = (): JSX.CSSProperties | string | undefined => {
    if (typeof props.style === 'string') return props.style
    return {
      color: props.color ?? 'currentColor',
      ...((props.style as JSX.CSSProperties) ?? {}),
    }
  }

  const hasAccessibleName = (): boolean =>
    Boolean(props['aria-label'] || props['aria-labelledby'] || props.title)

  const resolvedAriaHidden = (): JSX.HTMLAttributes<HTMLElement>['aria-hidden'] => {
    if (props['aria-hidden'] !== undefined) return props['aria-hidden']
    return hasAccessibleName() ? undefined : 'true'
  }

  const resolvedRole = (): JSX.HTMLAttributes<HTMLElement>['role'] => {
    if (props.role !== undefined) return props.role
    return hasAccessibleName() ? 'img' : undefined
  }

  return (
    <iconify-icon
      icon={props.name}
      width={props.size ?? '1em'}
      height={props.size ?? '1em'}
      class={props.class}
      style={styleObj()}
      rotate={props.rotate}
      flip={props.flip}
      title={props.title}
      aria-hidden={resolvedAriaHidden()}
      role={resolvedRole()}
      {...rest}
    />
  )
}
