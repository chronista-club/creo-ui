import focusRingJson from '../../../../tokens/focus-ring.json'
import containerJson from '../../../../tokens/layout/container.json'
import gridJson from '../../../../tokens/layout/grid.json'
import targetJson from '../../../../tokens/layout/target.json'
import marginJson from '../../../../tokens/margin/scale.json'
import motionDurationJson from '../../../../tokens/motion/duration.json'
import motionEasingJson from '../../../../tokens/motion/easing.json'
import radiusJson from '../../../../tokens/radius/scale.json'
import spacingJson from '../../../../tokens/spacing/scale.json'
import typoDisplayJson from '../../../../tokens/typography/display.json'
import typoIconJson from '../../../../tokens/typography/icon.json'
import typoLineHeightJson from '../../../../tokens/typography/line-height.json'
import typoSizeJson from '../../../../tokens/typography/size.json'
import typoWeightJson from '../../../../tokens/typography/weight.json'

const toPx = (raw: string): number => Number.parseFloat(raw)

export const SPACING_VAL = {
  xs: spacingJson.spacing.xs.$value,
  s: spacingJson.spacing.s.$value,
  m: spacingJson.spacing.m.$value,
  l: spacingJson.spacing.l.$value,
  xl: spacingJson.spacing.xl.$value,
} as const

export const SPACING_PX = {
  xs: toPx(SPACING_VAL.xs),
  s: toPx(SPACING_VAL.s),
  m: toPx(SPACING_VAL.m),
  l: toPx(SPACING_VAL.l),
  xl: toPx(SPACING_VAL.xl),
} as const

export const MARGIN_VAL = {
  xs: marginJson.margin.xs.$value,
  s: marginJson.margin.s.$value,
  m: marginJson.margin.m.$value,
  l: marginJson.margin.l.$value,
  xl: marginJson.margin.xl.$value,
} as const

export const MARGIN_PX = {
  xs: toPx(MARGIN_VAL.xs),
  s: toPx(MARGIN_VAL.s),
  m: toPx(MARGIN_VAL.m),
  l: toPx(MARGIN_VAL.l),
  xl: toPx(MARGIN_VAL.xl),
} as const

export const RADIUS_VAL = {
  none: radiusJson.radius.none.$value,
  xs: radiusJson.radius.xs.$value,
  s: radiusJson.radius.s.$value,
  m: radiusJson.radius.m.$value,
  l: radiusJson.radius.l.$value,
  xl: radiusJson.radius.xl.$value,
  full: radiusJson.radius.full.$value,
} as const

export const RADIUS_PX = {
  none: toPx(RADIUS_VAL.none),
  xs: toPx(RADIUS_VAL.xs),
  s: toPx(RADIUS_VAL.s),
  m: toPx(RADIUS_VAL.m),
  l: toPx(RADIUS_VAL.l),
  xl: toPx(RADIUS_VAL.xl),
  full: toPx(RADIUS_VAL.full),
} as const

export const TARGET_VAL = {
  tap: targetJson.layout.target.tap.$value,
  focus: targetJson.layout.target.focus.$value,
  hit: targetJson.layout.target.hit.$value,
} as const

export const CONTAINER_VAL = {
  xs: containerJson.layout.container.xs.$value,
  s: containerJson.layout.container.s.$value,
  m: containerJson.layout.container.m.$value,
  l: containerJson.layout.container.l.$value,
  xl: containerJson.layout.container.xl.$value,
} as const

export const GRID_COL_MIN_VAL = {
  xs: gridJson.layout.grid['col-min-xs'].$value,
  s: gridJson.layout.grid['col-min-s'].$value,
  m: gridJson.layout.grid['col-min-m'].$value,
  l: gridJson.layout.grid['col-min-l'].$value,
  xl: gridJson.layout.grid['col-min-xl'].$value,
} as const

export const TYPO_SIZE_VAL = {
  xs: typoSizeJson.typography.size.xs.$value,
  s: typoSizeJson.typography.size.s.$value,
  m: typoSizeJson.typography.size.m.$value,
  l: typoSizeJson.typography.size.l.$value,
  xl: typoSizeJson.typography.size.xl.$value,
} as const

export const TYPO_SIZE_PX = {
  xs: toPx(TYPO_SIZE_VAL.xs),
  s: toPx(TYPO_SIZE_VAL.s),
  m: toPx(TYPO_SIZE_VAL.m),
  l: toPx(TYPO_SIZE_VAL.l),
  xl: toPx(TYPO_SIZE_VAL.xl),
} as const

export const TYPO_DISPLAY_VAL = {
  xs: typoDisplayJson.typography.display.xs.$value,
  s: typoDisplayJson.typography.display.s.$value,
  m: typoDisplayJson.typography.display.m.$value,
  l: typoDisplayJson.typography.display.l.$value,
  xl: typoDisplayJson.typography.display.xl.$value,
} as const

export const TYPO_DISPLAY_PX = {
  xs: toPx(TYPO_DISPLAY_VAL.xs),
  s: toPx(TYPO_DISPLAY_VAL.s),
  m: toPx(TYPO_DISPLAY_VAL.m),
  l: toPx(TYPO_DISPLAY_VAL.l),
  xl: toPx(TYPO_DISPLAY_VAL.xl),
} as const

export const TYPO_ICON_VAL = {
  xs: typoIconJson.typography.icon.xs.$value,
  s: typoIconJson.typography.icon.s.$value,
  m: typoIconJson.typography.icon.m.$value,
  l: typoIconJson.typography.icon.l.$value,
  xl: typoIconJson.typography.icon.xl.$value,
} as const

export const TYPO_ICON_PX = {
  xs: toPx(TYPO_ICON_VAL.xs),
  s: toPx(TYPO_ICON_VAL.s),
  m: toPx(TYPO_ICON_VAL.m),
  l: toPx(TYPO_ICON_VAL.l),
  xl: toPx(TYPO_ICON_VAL.xl),
} as const

export const TYPO_WEIGHT_VAL = {
  regular: typoWeightJson.typography.weight.regular.$value,
  medium: typoWeightJson.typography.weight.medium.$value,
  semibold: typoWeightJson.typography.weight.semibold.$value,
  bold: typoWeightJson.typography.weight.bold.$value,
} as const

export const TYPO_LH_VAL = {
  tight: typoLineHeightJson.typography['line-height'].tight.$value,
  normal: typoLineHeightJson.typography['line-height'].normal.$value,
  relaxed: typoLineHeightJson.typography['line-height'].relaxed.$value,
} as const

export const FOCUS_RING_VAL = {
  width: focusRingJson['focus-ring'].width.$value,
  offset: focusRingJson['focus-ring'].offset.$value,
  haloWidth: focusRingJson['focus-ring']['halo-width'].$value,
  style: focusRingJson['focus-ring'].style.$value,
} as const

export const MOTION_DURATION_VAL = {
  instant: motionDurationJson.motion.duration.instant.$value,
  fast: motionDurationJson.motion.duration.fast.$value,
  normal: motionDurationJson.motion.duration.normal.$value,
  slow: motionDurationJson.motion.duration.slow.$value,
  lazy: motionDurationJson.motion.duration.lazy.$value,
} as const

export const MOTION_DURATION_MS = {
  instant: toPx(MOTION_DURATION_VAL.instant),
  fast: toPx(MOTION_DURATION_VAL.fast),
  normal: toPx(MOTION_DURATION_VAL.normal),
  slow: toPx(MOTION_DURATION_VAL.slow),
  lazy: toPx(MOTION_DURATION_VAL.lazy),
} as const

export const MOTION_EASING_VAL = {
  linear: motionEasingJson.motion.easing.linear.$value,
  in: motionEasingJson.motion.easing.in.$value,
  out: motionEasingJson.motion.easing.out.$value,
  inOut: motionEasingJson.motion.easing['in-out'].$value,
  spring: motionEasingJson.motion.easing.spring.$value,
} as const
