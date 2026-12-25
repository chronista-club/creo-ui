export type CUDialogSize = 's' | 'm' | 'l'
export type CUDialogVariant = 'default' | 'destructive'

export interface CUDialogOptions {
  /** ダイアログ最大幅 (default: `'m'` = 480px、`s` = 320px、`l` = 720px) */
  size?: CUDialogSize
  /** 視覚バリアント (`'destructive'` でタイトルにエラー色を適用) */
  variant?: CUDialogVariant
  /** `.creo-dialog` の後ろに連結する追加 class */
  class?: string
}

export interface CUDialogAttrs {
  class: string
  'data-size': CUDialogSize | undefined
  'data-variant': 'destructive' | undefined
}

/** `CUDialogOptions` から `<dialog class="creo-dialog">` の DOM 属性を導出する純粋関数 */
export function cuDialogAttrs(opts: CUDialogOptions): CUDialogAttrs {
  return {
    class: opts.class ? `creo-dialog ${opts.class}` : 'creo-dialog',
    'data-size': opts.size,
    'data-variant': opts.variant === 'destructive' ? 'destructive' : undefined,
  }
}
