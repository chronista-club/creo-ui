export { type CUButtonOptions, cuButtonAttrs } from './button-attrs'
export type {
  CUButtonComponent,
  CUButtonOwnProps,
  CUButtonProps,
  CUButtonSize,
  CUButtonVariant,
} from './CUButton'
export { CUButton } from './CUButton'
export type {
  CUPinnableTabBarLabels,
  CUPinnableTabBarProps,
  CUPinnableTabItem,
} from './CUPinnableTabBar'
export { CUPinnableTabBar } from './CUPinnableTabBar'
export type {
  CUTabItem,
  CUTabListProps,
  CUTabPanelProps,
  CUTabProps,
  CUTabsActivationMode,
  CUTabsAttrs,
  CUTabsMountMode,
  CUTabsOptions,
  CUTabsOrientation,
  CUTabsProps,
  CUTabsSize,
  CUTabsVariant,
} from './CUTabs'
export { CUTab, CUTabList, CUTabPanel, CUTabs } from './CUTabs'
export type {
  CUPinnableTabController,
  CUPinnableTabInit,
  CUPinnableTabSnapshot,
} from './pinnable-tab-state'
export {
  closePinnableTab,
  createPinnableTabSnapshot,
  createPinnableTabState,
  focusPinnableTab,
  isPinnableTabPinned,
  orderedPinnableTabIDs,
  parsePinnableTabSnapshot,
  pinPinnableTab,
  prunePinnableTabs,
  togglePinnableTab,
  unpinPinnableTab,
} from './pinnable-tab-state'
export { cuTabsAttrs } from './tabs-attrs'

/** 階層ツリー項目モデル（consumer 側アウトライナ / アクション行の共通ノード型） */
export interface OutlinerNode {
  id: string
  text: string
  children?: OutlinerNode[]
  collapsed?: boolean
  done?: boolean
  meta?: string
}
