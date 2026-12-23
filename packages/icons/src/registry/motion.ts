import '../generated/registries/motion'
import type { IconName } from '../core/types'

/** Self-animated SMIL spinner/pending icons (`svg-spinners`, no CSS keyframes required). */
export const MOTION = {
  default: 'svg-spinners:90-ring' as IconName,
  spawn: 'svg-spinners:bars-rotate-fade' as IconName,
  request: 'svg-spinners:3-dots-bounce' as IconName,
  notify: 'svg-spinners:pulse-3' as IconName,
  scan: 'svg-spinners:ring-resize' as IconName,
  build: 'svg-spinners:bars-scale' as IconName,
  gooey: 'svg-spinners:gooey-balls-1' as IconName,
  wifi: 'svg-spinners:wifi' as IconName,
  clock: 'svg-spinners:clock' as IconName,
} as const

export type MotionIconKey = keyof typeof MOTION
