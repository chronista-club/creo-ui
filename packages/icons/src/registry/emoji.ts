import '../generated/registries/emoji'
import type { IconName } from '../core/types'

/** Cross-platform SVG emoji icons (`noto`). */
export const EMOJI = {
  smile: 'noto:smiling-face-with-smiling-eyes' as IconName,
  thinking: 'noto:thinking-face' as IconName,
  sad: 'noto:disappointed-face' as IconName,
  surprise: 'noto:astonished-face' as IconName,
  rocket: 'noto:rocket' as IconName,
  sparkles: 'noto:sparkles' as IconName,
  fire: 'noto:fire' as IconName,
  warning: 'noto:warning' as IconName,
  check: 'noto:check-mark' as IconName,
  cross: 'noto:cross-mark' as IconName,
  bell: 'noto:bell' as IconName,
  speechBalloon: 'noto:speech-balloon' as IconName,
  bookOpen: 'noto:open-book' as IconName,
  compass: 'noto:compass' as IconName,
  herb: 'noto:herb' as IconName,
  electricPlug: 'noto:electric-plug' as IconName,
  snake: 'noto:snake' as IconName,
  globe: 'noto:globe-showing-asia-australia' as IconName,
  handshake: 'noto:handshake' as IconName,
  party: 'noto:party-popper' as IconName,
  thumbsUp: 'noto:thumbs-up' as IconName,
  eyes: 'noto:eyes' as IconName,
} as const

export type EmojiIconKey = keyof typeof EMOJI
