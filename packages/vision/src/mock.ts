import type { VisionListener, VisionSource, VisionUpdate } from './source'
import type { GestureEvent } from './types'

export type MockPattern = 'static' | 'orbit' | 'wave' | 'pinch-tap'

export interface MockSourceOptions {
  /** default `'orbit'` */
  pattern?: MockPattern
  /** 1 周期の長さ (ms, default 2000) */
  interval?: number
  /** emit 間隔 (ms, default 33) */
  frameInterval?: number
  /** Pinch toggle 周期 (ms, default 1500) */
  pinchPeriod?: number
}

/** 実カメラ不要の合成データ `VisionSource` を生成 */
export function createMockSource(options: MockSourceOptions = {}): VisionSource {
  const pattern = options.pattern ?? 'orbit'
  const interval = options.interval ?? 2000
  const frameInterval = options.frameInterval ?? 33
  const pinchPeriod = options.pinchPeriod ?? 1500

  const listeners = new Set<VisionListener>()
  let timer: ReturnType<typeof setInterval> | null = null
  let startTime = 0

  const dispatch = (update: VisionUpdate): void => {
    for (const l of listeners) l(update)
  }

  const tick = (): void => {
    const elapsed = Date.now() - startTime
    const phase = (elapsed % interval) / interval

    const angle = phase * Math.PI * 2
    const x = 0.5 + Math.cos(angle) * 0.2
    const y = 0.5 + Math.sin(angle) * 0.2
    const active =
      pattern === 'pinch-tap' || pattern === 'orbit'
        ? Math.floor(elapsed / pinchPeriod) % 2 === 0
        : false

    dispatch({
      type: 'hand-pinch',
      data: {
        active,
        x,
        y,
        z: Math.sin(angle * 2) * 0.1,
        confidence: 0.9,
      },
    })

    const headPhase = phase * Math.PI * 2
    dispatch({
      type: 'head-pose',
      data: {
        pitch: Math.sin(headPhase) * 5,
        yaw: Math.cos(headPhase * 0.7) * 8,
        roll: Math.sin(headPhase * 0.3) * 2,
        confidence: 0.95,
      },
    })

    dispatch({
      type: 'face-mesh',
      data: { present: true, focused: true, confidence: 0.9 },
    })

    if (pattern === 'wave' && phase < 0.05) {
      const event: GestureEvent = {
        type: 'wave',
        timestamp: Date.now(),
        confidence: 0.85,
      }
      dispatch({ type: 'gesture', data: event })
    }
  }

  return {
    async start() {
      if (timer !== null) return
      startTime = Date.now()
      timer = setInterval(tick, frameInterval)
    },
    stop() {
      if (timer !== null) {
        clearInterval(timer)
        timer = null
      }
      dispatch({ type: 'hand-pinch', data: null })
      dispatch({ type: 'head-pose', data: null })
      dispatch({ type: 'face-mesh', data: null })
    },
    on(listener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    isRunning() {
      return timer !== null
    },
  }
}

/** カメラ不可・権限拒否時用の no-op `VisionSource` */
export function createDisabledSource(): VisionSource {
  return {
    async start() {
      // no-op
    },
    stop() {
      // no-op
    },
    on() {
      return () => {}
    },
    isRunning() {
      return false
    },
  }
}
