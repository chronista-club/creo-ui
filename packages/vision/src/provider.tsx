import type { JSX } from '@solidjs/web'
import { type Accessor, createContext, createSignal, onSettled, useContext } from 'solid-js'
import type { VisionSource } from './source'
import type {
  FaceMesh,
  GestureEvent,
  HandPinch,
  HandPointing,
  HeadPose,
  VisionErrorKind,
  VisionState,
} from './types'

/** Vision context の公開契約 */
export interface VisionContextValue {
  state: Accessor<VisionState>
  handPinch: Accessor<HandPinch | null>
  handPointing: Accessor<HandPointing | null>
  headPose: Accessor<HeadPose | null>
  faceMesh: Accessor<FaceMesh | null>
  onGesture: (callback: (event: GestureEvent) => void) => () => void
  start: () => Promise<void>
  stop: () => void
}

const VisionCtx = createContext<VisionContextValue | null>(null)

export interface VisionProviderProps {
  /** Provider がライフサイクル (start / stop / unmount 時解放) を管理する推論 source */
  source: VisionSource
  /** Mount 時に `start()` を自動実行するか (default `false` = 明示 opt-in) */
  autoStart?: boolean
  children?: JSX.Element
}

function classifyStartError(err: unknown): {
  kind: VisionErrorKind
  message: string
} {
  const name = err instanceof Error ? err.name : ''
  const message = err instanceof Error ? err.message : String(err)

  if (
    name === 'NotAllowedError' ||
    name === 'PermissionDeniedError' ||
    name === 'SecurityError' ||
    /\b(permission|not allowed|denied)\b/i.test(message)
  ) {
    return { kind: 'permission', message }
  }

  if (
    name === 'NotFoundError' ||
    name === 'DevicesNotFoundError' ||
    name === 'NotReadableError' ||
    name === 'TrackStartError' ||
    name === 'OverconstrainedError' ||
    /mediaDevices unavailable|device not found|requested device not found/i.test(message)
  ) {
    return { kind: 'unavailable', message }
  }

  return { kind: 'runtime', message }
}

/** `VisionSource` の購読・ライフサイクルと Solid signals を提供する provider */
export function VisionProvider(props: VisionProviderProps): JSX.Element {
  const [state, setState] = createSignal<VisionState>({
    ready: false,
    enabled: false,
    permission: 'unknown',
  })
  const [handPinch, setHandPinch] = createSignal<HandPinch | null>(null)
  const [handPointing, setHandPointing] = createSignal<HandPointing | null>(null)
  const [headPose, setHeadPose] = createSignal<HeadPose | null>(null)
  const [faceMesh, setFaceMesh] = createSignal<FaceMesh | null>(null)
  const gestureListeners = new Set<(event: GestureEvent) => void>()

  let activeSource: VisionSource = props.source
  let generation = 0
  let disposed = false
  let enabledFlag = false
  let inFlightStart: Promise<void> | null = null
  let inFlightSource: VisionSource | null = null

  const start = (): Promise<void> => {
    if (disposed) return Promise.resolve()
    const targetSource = props.source
    activeSource = targetSource
    if (inFlightStart && inFlightSource === targetSource) {
      return inFlightStart
    }
    if (enabledFlag && targetSource.isRunning()) {
      return Promise.resolve()
    }

    const gen = ++generation
    inFlightSource = targetSource
    setState((s) => ({
      ...s,
      permission: s.permission === 'granted' ? 'granted' : 'pending',
      error: undefined,
      errorKind: undefined,
    }))

    const task = (async () => {
      try {
        await targetSource.start()
        if (disposed || gen !== generation || activeSource !== targetSource) {
          targetSource.stop()
          return
        }
        enabledFlag = true
        setState({
          ready: true,
          enabled: true,
          permission: 'granted',
        })
      } catch (err) {
        if (disposed || gen !== generation || activeSource !== targetSource) {
          targetSource.stop()
          return
        }
        enabledFlag = false
        const { kind, message } = classifyStartError(err)
        setState((prev) => ({
          ready: false,
          enabled: false,
          permission:
            kind === 'permission'
              ? 'denied'
              : prev.permission === 'pending'
                ? 'unknown'
                : prev.permission,
          error: message,
          errorKind: kind,
        }))
      } finally {
        if (gen === generation) {
          inFlightStart = null
          inFlightSource = null
        }
      }
    })()

    inFlightStart = task
    return task
  }

  const stop = (): void => {
    generation += 1
    enabledFlag = false
    inFlightStart = null
    inFlightSource = null
    activeSource.stop()
    setState((s) => ({
      ...s,
      enabled: false,
      permission: s.permission === 'pending' ? 'unknown' : s.permission,
    }))
  }

  const ctx: VisionContextValue = {
    state,
    handPinch,
    handPointing,
    headPose,
    faceMesh,
    onGesture(callback) {
      gestureListeners.add(callback)
      return () => gestureListeners.delete(callback)
    },
    start,
    stop,
  }

  onSettled(() => {
    disposed = false
    const boundSource = props.source
    if (activeSource !== boundSource) {
      generation += 1
      enabledFlag = false
      inFlightStart = null
      inFlightSource = null
      activeSource.stop()
      activeSource = boundSource
      setHandPinch(null)
      setHandPointing(null)
      setHeadPose(null)
      setFaceMesh(null)
      setState((s) => ({
        ...s,
        ready: false,
        enabled: false,
        permission: s.permission === 'pending' ? 'unknown' : s.permission,
      }))
    }

    const unsubscribe = boundSource.on((update) => {
      if (disposed || activeSource !== boundSource) return
      switch (update.type) {
        case 'hand-pinch':
          setHandPinch(update.data)
          break
        case 'hand-pointing':
          setHandPointing(update.data)
          break
        case 'head-pose':
          setHeadPose(update.data)
          break
        case 'face-mesh':
          setFaceMesh(update.data)
          break
        case 'gesture':
          for (const cb of gestureListeners) cb(update.data)
          break
        case 'error':
          setState((s) => ({ ...s, error: update.data.message, errorKind: 'runtime' }))
          break
      }
    })

    if (props.autoStart) {
      void start()
    }

    return () => {
      disposed = true
      generation += 1
      enabledFlag = false
      inFlightStart = null
      inFlightSource = null
      unsubscribe()
      boundSource.stop()
    }
  })

  return <VisionCtx value={ctx}>{props.children}</VisionCtx>
}

/** Vision context にアクセスする hook (`<VisionProvider>` 外では throw) */
export function useVision(): VisionContextValue {
  const ctx = useContext(VisionCtx)
  if (!ctx) {
    throw new Error('[creo-ui-vision] useVision() must be used inside <VisionProvider>')
  }
  return ctx
}
