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
