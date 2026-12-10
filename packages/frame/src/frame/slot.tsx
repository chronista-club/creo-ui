import type { JSX } from '@solidjs/web'
import { createMemo } from 'solid-js'
import { respectsReducedMotion } from '../motion/reduced-motion'
import { duration, ease } from '../motion/tokens'
import { useFrame } from './provider'
import type { SlotPlacement } from './types'
import { buildTransformString, DEFAULT_PLACEMENT, mergePlacement } from './utils'

export interface FrameSlotProps {
  /** `Frame.slots` のキー */
  name: string
  /** 現 Frame に slot 定義がない時の fallback placement */
  fallback?: SlotPlacement
  class?: string
  children?: JSX.Element
}

const KNOWN_EASING_TOKENS = new Set(['linear', 'in', 'out', 'in-out', 'spring'])

function resolveEasing(value: string | undefined): string {
  if (!value) return ease('spring')
  if (KNOWN_EASING_TOKENS.has(value)) {
    return ease(value as Parameters<typeof ease>[0])
  }
  return value
}

/** 現 Frame の slot 配置を購読して 3D transform / opacity を適用 (`prefers-reduced-motion` 時は即 snap) */
export function FrameSlot(props: FrameSlotProps): JSX.Element {
  const { currentFrame } = useFrame()

  const placement = createMemo<SlotPlacement>(() => {
    const f = currentFrame()
    const slot = f?.slots[props.name]
    return mergePlacement(DEFAULT_PLACEMENT, slot ?? props.fallback)
  })

  const transform = createMemo(() => buildTransformString(placement()))

  const transition = createMemo(() => {
    if (respectsReducedMotion()) return 'none'
    const t = currentFrame()?.transition
    const ms = t?.duration ?? duration('slow')
    const easing = resolveEasing(t?.easing)
    return `transform ${ms}ms ${easing}, opacity ${ms}ms ${easing}`
  })

  return (
    <div
      class={`creo-frame-slot ${props.class ?? ''}`.trim()}
      data-slot={props.name}
      style={{
        position: 'absolute',
        inset: '0',
        transform: transform(),
        opacity: placement().opacity ?? 1,
        transition: transition(),
        'transform-style': 'preserve-3d',
        'will-change': 'transform, opacity',
      }}
    >
      {props.children}
    </div>
  )
}
