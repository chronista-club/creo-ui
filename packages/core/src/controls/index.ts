/**
 * creo-ui/controls — interactive component primitives
 *
 * `shells/` (Layered Surface の layout grammar) とは別系統の、ユーザー操作を
 * 起動する atomic control primitive 群。対応する CSS-only component
 * (`components/*.css`) を type-safe に wrap し、data 属性で variant / state を表現する。
 */

export { type CUButtonOptions, cuButtonAttrs } from './button-attrs'
export type { CUButtonProps, CUButtonSize, CUButtonVariant } from './CUButton'
export { CUButton } from './CUButton'

/** 階層ツリー項目モデル（consumer 側アウトライナ / アクション行の共通ノード型） */
export interface OutlinerNode {
  id: string
  text: string
  children?: OutlinerNode[]
  collapsed?: boolean
  done?: boolean
  meta?: string
}
