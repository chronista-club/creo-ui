import type { FaceMesh, GestureEvent, HandPinch, HandPointing, HeadPose } from './types'

/** `VisionSource` から発火される連続値・離散イベントの判別共用体 */
export type VisionUpdate =
  | { type: 'hand-pinch'; data: HandPinch | null }
  | { type: 'hand-pointing'; data: HandPointing | null }
  | { type: 'head-pose'; data: HeadPose | null }
  | { type: 'face-mesh'; data: FaceMesh | null }
  | { type: 'gesture'; data: GestureEvent }
  | { type: 'error'; data: { message: string } }

export type VisionListener = (update: VisionUpdate) => void

/** 差替可能な推論エンジン契約 (`<VisionProvider source={...}>`) */
export interface VisionSource {
  start(): Promise<void>
  stop(): void
  /** Update 購読 (戻り値で解除) */
  on(listener: VisionListener): () => void
  isRunning(): boolean
}
