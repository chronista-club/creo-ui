import '../core/registerSharedIcons'
import '../generated/registries/system'
import type { IconName } from '../core/types'
import { SHARED } from '../generated/catalog'

/** Common actions use the shared Phosphor catalog; unmatched legacy names stay available. */
export const SYSTEM = {
  microphone: SHARED.microphone,
  stop: SHARED.stop,
  settings: SHARED.gear,
  settingsActive: SHARED.gearSix,
  search: SHARED.search,
  close: SHARED.close,
  check: SHARED.check,
  checkActive: SHARED.checkCircle,
  chevronUp: SHARED.chevronUp,
  chevronDown: SHARED.chevronDown,
  chevronLeft: SHARED.chevronLeft,
  chevronRight: SHARED.chevronRight,
  more: SHARED.dotsHorizontal,
  menu: SHARED.list,
  add: SHARED.plus,
  remove: 'mingcute:minimize-line' as IconName,
  edit: SHARED.pencilSimple,
  copy: SHARED.copy,
  trash: SHARED.trash,
} as const

export type SystemIconKey = keyof typeof SYSTEM
