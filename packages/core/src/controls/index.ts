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
  CUDialogAttrs,
  CUDialogBodyProps,
  CUDialogCloseProps,
  CUDialogCloseReason,
  CUDialogFooterProps,
  CUDialogHeaderProps,
  CUDialogOptions,
  CUDialogProps,
  CUDialogSize,
  CUDialogTitleProps,
  CUDialogVariant,
} from './CUDialog'
export {
  CUDialog,
  CUDialogBody,
  CUDialogClose,
  CUDialogFooter,
  CUDialogHeader,
  CUDialogTitle,
} from './CUDialog'
export type {
  CUPillGroupAttrs,
  CUPillGroupLabelDisplay,
  CUPillGroupOptions,
  CUPillGroupProps,
  CUPillGroupSize,
  CUPillGroupTone,
  CUPillItemProps,
  CUPillItemSpec,
  CUPillRailProps,
  CUPillRailSpec,
} from './CUPillGroup'
export { CUPillGroup, CUPillItem, CUPillRail } from './CUPillGroup'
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
export type { CUToastProps, CUToastRegionProps } from './CUToast'
export { CUToast, CUToastRegion, cuToastRole } from './CUToast'
export { cuDialogAttrs } from './dialog-attrs'
export {
  cuPillGroupAttrs,
  easeOutPillGlide,
  PILL_GROUP_CURSOR_BEATS,
  PILL_GROUP_DEFAULT_BPM,
  PILL_GROUP_GLIDE_MS,
  PILL_GROUP_INK_FLIP_RATIO,
  PILL_GROUP_SETTLE_MS,
  pillCursorDecayDurationMs,
  pillInkFlipDelayMs,
} from './pill-group-attrs'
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
export type {
  CUToaster,
  CUToasterOptions,
  CUToastInput,
  CUToastPlacement,
  CUToastRecord,
  CUToastShorthandOptions,
  CUToastVariant,
} from './toaster'
export { createToaster } from './toaster'

/** 階層ツリー項目モデル（consumer 側アウトライナ / アクション行の共通ノード型） */
export interface OutlinerNode {
  id: string
  text: string
  children?: OutlinerNode[]
  collapsed?: boolean
  done?: boolean
  meta?: string
}
