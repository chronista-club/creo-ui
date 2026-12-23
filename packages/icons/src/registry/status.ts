import '../generated/registries/status'
import type { IconName } from '../core/types'

/** Semantic status icons (`mingcute` line/fill pairs and `svg-spinners` loading indicators). */
export const STATUS = {
  success: 'mingcute:check-circle-line' as IconName,
  successActive: 'mingcute:check-circle-fill' as IconName,
  error: 'mingcute:close-circle-line' as IconName,
  errorActive: 'mingcute:close-circle-fill' as IconName,
  warning: 'mingcute:warning-line' as IconName,
  warningActive: 'mingcute:warning-fill' as IconName,
  info: 'mingcute:information-line' as IconName,
  infoActive: 'mingcute:information-fill' as IconName,
  question: 'mingcute:question-line' as IconName,
  questionActive: 'mingcute:question-fill' as IconName,
  loading: 'svg-spinners:bars-rotate-fade' as IconName,
  loadingRing: 'svg-spinners:90-ring' as IconName,
  loadingDots: 'svg-spinners:3-dots-bounce' as IconName,
  loadingPulse: 'svg-spinners:pulse-3' as IconName,
} as const

export type StatusIconKey = keyof typeof STATUS
