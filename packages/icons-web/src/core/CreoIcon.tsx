// Side-effect import registers the <iconify-icon> custom element; without it browsers treat the tag as inert.
import { addCollection } from 'iconify-icon'
import { sharedIconData } from '../generated/catalog'

addCollection({ prefix: 'creo', icons: sharedIconData })

import type { JSX } from '@solidjs/web'
import type { Component } from 'solid-js'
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
      } & Pick<JSX.HTMLAttributes<HTMLElement>, 'id' | 'ref'>
    }
  }
}

export interface CreoIconProps {
  name: IconName
  size?: number | string
  color?: string
  class?: string
  style?: JSX.CSSProperties | string
  rotate?: 0 | 90 | 180 | 270
  flip?: 'horizontal' | 'vertical' | 'both'
  title?: string
}

/** Renders `<iconify-icon>` defaulting to `1em` size and `currentColor`. */
export const CreoIcon: Component<CreoIconProps> = (props) => {
  const styleObj = (): JSX.CSSProperties | string | undefined => {
    if (typeof props.style === 'string') return props.style
    return {
      color: props.color ?? 'currentColor',
      ...((props.style as JSX.CSSProperties) ?? {}),
    }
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
    />
  )
}
