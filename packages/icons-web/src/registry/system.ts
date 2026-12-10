import type { IconName } from '../core/types'

/** Common UI action and navigation icons (`mingcute`). */
export const SYSTEM = {
  settings: 'mingcute:settings-3-line' as IconName,
  settingsActive: 'mingcute:settings-3-fill' as IconName,
  search: 'mingcute:search-line' as IconName,
  close: 'mingcute:close-line' as IconName,
  check: 'mingcute:check-line' as IconName,
  checkActive: 'mingcute:check-fill' as IconName,
  chevronUp: 'mingcute:up-line' as IconName,
  chevronDown: 'mingcute:down-line' as IconName,
  chevronLeft: 'mingcute:left-line' as IconName,
  chevronRight: 'mingcute:right-line' as IconName,
  more: 'mingcute:more-3-line' as IconName,
  menu: 'mingcute:menu-line' as IconName,
  add: 'mingcute:add-line' as IconName,
  remove: 'mingcute:minus-line' as IconName,
  edit: 'mingcute:edit-line' as IconName,
  copy: 'mingcute:copy-line' as IconName,
  trash: 'mingcute:delete-line' as IconName,
} as const

export type SystemIconKey = keyof typeof SYSTEM
