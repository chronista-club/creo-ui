import type { JSX } from '@solidjs/web'
import { type Accessor, createContext, createMemo, createSignal, useContext } from 'solid-js'
import type { Frame, Gaze } from './types'
import { DEFAULT_GAZE, formatGaze, formatPerspective } from './utils'

/** Frame context の公開契約 */
export interface FrameContextValue {
  currentFrame: Accessor<Frame | undefined>
  currentFrameId: Accessor<string>
  frames: Accessor<ReadonlyMap<string, Frame>>
  /** Frame を切替 (未登録 id は warn して no-op、runtime gaze override は解除) */
  setFrame: (id: string) => void
  /** 有効な gaze (`override > Frame.gaze > DEFAULT_GAZE`) */
  gaze: Accessor<Gaze>
  /** runtime で視点を上書き (`undefined` で解除) */
  setGaze: (gaze: Gaze | undefined) => void
}

const FrameCtx = createContext<FrameContextValue | null>(null)

export interface FrameProviderProps {
  frames: readonly Frame[]
  /** 初期 Frame id (default `frames[0].id`) */
  initial?: string
  class?: string
  children?: JSX.Element
}

/** Frame 状態と 3D perspective コンテナを提供する SolidJS provider */
export function FrameProvider(props: FrameProviderProps): JSX.Element {
  const framesMap = createMemo<ReadonlyMap<string, Frame>>(() => {
    return new Map(props.frames.map((f) => [f.id, f]))
  })

  const initialId = (): string => {
    const requested = props.initial
    if (requested && framesMap().has(requested)) return requested
    return props.frames[0]?.id ?? ''
  }

  const [currentId, setCurrentId] = createSignal(initialId())

  const currentFrame = createMemo(() => framesMap().get(currentId()))

  const [gazeOverride, setGazeOverride] = createSignal<Gaze | undefined>(undefined)

  const setFrame = (id: string): void => {
    if (!framesMap().has(id)) {
      // eslint-disable-next-line no-console
      console.warn(`[creo-ui-frame] setFrame: frame "${id}" not registered`)
      return
    }
    setGazeOverride(undefined)
    setCurrentId(id)
  }

  const setGaze = (gaze: Gaze | undefined): void => {
    setGazeOverride(gaze ? { ...gaze } : undefined)
  }

  const gaze = createMemo<Gaze>(() => gazeOverride() ?? currentFrame()?.gaze ?? DEFAULT_GAZE)

  const ctx: FrameContextValue = {
    currentFrame,
    currentFrameId: currentId,
    frames: framesMap,
    setFrame,
    gaze,
    setGaze,
  }

  const perspective = createMemo(() => formatPerspective(currentFrame()?.perspective))
  const perspectiveOrigin = createMemo(() => formatGaze(gaze()))

  return (
    <FrameCtx value={ctx}>
      <div
        class={`creo-frame-root ${props.class ?? ''}`.trim()}
        data-frame={currentId()}
        style={{
          perspective: perspective(),
          'perspective-origin': perspectiveOrigin(),
          'transform-style': 'preserve-3d',
          position: 'relative',
        }}
      >
        {props.children}
      </div>
    </FrameCtx>
  )
}

/** Frame context にアクセスする hook。 Provider 外で呼ぶと throw */
export function useFrame(): FrameContextValue {
  const ctx = useContext(FrameCtx)
  if (!ctx) {
    throw new Error('[creo-ui-frame] useFrame() must be used inside <FrameProvider>')
  }
  return ctx
}
