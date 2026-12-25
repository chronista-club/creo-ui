export type CUTabsVariant = 'underline' | 'pill'
export type CUTabsSize = 's' | 'm' | 'l'
export type CUTabsOrientation = 'horizontal' | 'vertical'
export type CUTabsActivationMode = 'automatic' | 'manual'
export type CUTabsMountMode = 'keep-mounted' | 'lazy' | 'unmount'

export interface CUTabsOptions {
  /** 視覚スタイル (default: `'underline'`) */
  variant?: CUTabsVariant
  /** size tier (default: `'m'`) */
  size?: CUTabsSize
  /** タブ並びの軸 (default: `'horizontal'`) */
  orientation?: CUTabsOrientation
  /** `.creo-tabs` の後ろに連結する追加 class */
  class?: string
}

export interface CUTabsAttrs {
  class: string
  'data-variant': CUTabsVariant | undefined
  'data-size': CUTabsSize | undefined
  'data-orientation': CUTabsOrientation | undefined
}

/** `CUTabsOptions` からルート `.creo-tabs` の DOM 属性を導出する純粋関数 */
export function cuTabsAttrs(opts: CUTabsOptions): CUTabsAttrs {
  return {
    class: opts.class ? `creo-tabs ${opts.class}` : 'creo-tabs',
    'data-variant': opts.variant === 'underline' ? undefined : opts.variant,
    'data-size': opts.size === 'm' ? undefined : opts.size,
    'data-orientation': opts.orientation === 'vertical' ? 'vertical' : undefined,
  }
}
