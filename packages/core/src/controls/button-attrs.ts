export type CUButtonVariant = 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger'
export type CUButtonSize = 's' | 'm' | 'l'

export interface CUButtonOptions {
  /** 視覚的強度 (default: primary) */
  variant?: CUButtonVariant
  /** size tier (default: m) */
  size?: CUButtonSize
  /** toggle 押下状態 (`true`/`false` → `aria-pressed`、未指定時は属性出力なし) */
  pressed?: boolean
  /** 処理中状態 (`true` で `data-loading="true"` + `aria-busy="true"`) */
  loading?: boolean
  /** `creo-btn` の後ろに連結する追加 class */
  class?: string
}

export interface CUButtonAttrs {
  class: string
  'data-variant': CUButtonVariant | undefined
  'data-size': CUButtonSize | undefined
  'aria-pressed': 'true' | 'false' | undefined
  'data-loading': 'true' | undefined
  'aria-busy': 'true' | undefined
}

/** `CUButtonOptions` から描画毎の DOM 属性を導出する純粋関数 */
export function cuButtonAttrs(opts: CUButtonOptions): CUButtonAttrs {
  return {
    class: opts.class ? `creo-btn ${opts.class}` : 'creo-btn',
    'data-variant': opts.variant,
    'data-size': opts.size,
    'aria-pressed': opts.pressed === undefined ? undefined : opts.pressed ? 'true' : 'false',
    'data-loading': opts.loading ? 'true' : undefined,
    'aria-busy': opts.loading ? 'true' : undefined,
  }
}
