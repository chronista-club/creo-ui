import type { Accessor } from 'solid-js'
import { onCleanup } from 'solid-js'
import { useVision } from './provider'
import type {
  FaceMesh,
  GestureEvent,
  HandPinch,
  HandPointing,
  HeadPose,
  VisionState,
} from './types'

/** Vision system 全体 state の signal accessor */
export function useVisionState(): Accessor<VisionState> {
  return useVision().state
}

/** Hand pinch signal accessor */
export function useHandPinch(): Accessor<HandPinch | null> {
  return useVision().handPinch
}

/** Hand pointing signal accessor */
export function useHandPointing(): Accessor<HandPointing | null> {
  return useVision().handPointing
}

/** Head pose signal accessor (pitch / yaw / roll, deg) */
export function useHeadPose(): Accessor<HeadPose | null> {
  return useVision().headPose
}

/** Face mesh signal accessor */
export function useFaceMesh(): Accessor<FaceMesh | null> {
  return useVision().faceMesh
}

/** Face presence boolean accessor */
export function useFacePresence(): Accessor<boolean> {
  const face = useFaceMesh()
  return () => face()?.present ?? false
}

/** 離散 gesture event を購読 (`onCleanup` で自動解除) */
export function useGesture(callback: (event: GestureEvent) => void): void {
  const unsubscribe = useVision().onGesture(callback)
  onCleanup(unsubscribe)
}
