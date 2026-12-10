import {
  bind,
  cssVarNumberTarget,
  number,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { type Frame, FrameProvider, useFrame } from '@chronista-club/creo-ui-frame'
import EditorModeToggle from './EditorModeToggle'

const GAZE_FRAME: Frame = {
  id: 'gaze',
  slots: {},
  perspective: 'var(--_gaze-persp, 1400px)',
  gaze: { x: '50%', y: '42%' },
}

function gazePct(value: number | string | undefined): number {
  if (typeof value === 'number') return value
  const n = value ? Number.parseFloat(value) : Number.NaN
  return Number.isFinite(n) ? n : 50
}

/** Interactive gaze (`perspective-origin`) preview bound to the root `EditorHostProvider`. */
export default function GazeLivePreview() {
  return (
    <>
      <FrameProvider frames={[GAZE_FRAME]} class="docs-horizon">
        <GazeScene />
      </FrameProvider>
      <EditorModeToggle />
    </>
  )
}

function GazeScene() {
  const { gaze, setGaze } = useFrame()

  const gx = () => gazePct(gaze().x)
  const gy = () => gazePct(gaze().y)

  const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))

  const moveTo = (el: HTMLElement, clientX: number, clientY: number) => {
    const rect = el.getBoundingClientRect()
    const x = clamp(((clientX - rect.left) / rect.width) * 100, 6, 94)
    const y = clamp(((clientY - rect.top) / rect.height) * 100, 14, 66)
    setGaze({ x: `${x.toFixed(1)}%`, y: `${y.toFixed(1)}%` })
  }

  const onPointerDown = (e: PointerEvent) => {
    const el = e.currentTarget as HTMLElement
    el.setPointerCapture(e.pointerId)
    moveTo(el, e.clientX, e.clientY)
  }
  const onPointerMove = (e: PointerEvent) => {
    const el = e.currentTarget as HTMLElement
    if (!el.hasPointerCapture(e.pointerId)) return
    moveTo(el, e.clientX, e.clientY)
  }

  const binders = [
    bind({
      target: signalTarget('gaze.x', gx, (v) => setGaze({ x: `${v}%`, y: gaze().y })),
      control: number({ min: 6, max: 94, step: 1, unit: '%', variant: 'slider' }),
      placement: {
        semantic: 'tool',
        group: 'gaze',
        label: '消失点 X (perspective-origin)',
        order: 1,
        scope: 'component',
      },
    }),
    bind({
      target: signalTarget('gaze.y', gy, (v) => setGaze({ x: gaze().x, y: `${v}%` })),
      control: number({ min: 14, max: 66, step: 1, unit: '%', variant: 'slider' }),
      placement: {
        semantic: 'tool',
        group: 'gaze',
        label: '水平線 Y (horizon)',
        order: 2,
        scope: 'component',
      },
    }),
    bind({
      target: cssVarNumberTarget('gaze.persp', '--_gaze-persp', 1400, 'px'),
      control: number({ min: 600, max: 2400, step: 50, unit: 'px', variant: 'slider' }),
      placement: {
        semantic: 'tool',
        group: 'perspective',
        label: 'Perspective (--_gaze-persp)',
        order: 1,
        scope: 'token',
      },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'gaze-live-preview' })

  return (
    <div
      ref={selectable}
      class="docs-horizon-inner"
      style={{ '--gx': String(gx()), '--gy': String(gy()) }}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      role="application"
      aria-label="視線 (注視点) を動かして 3D grid の収束を確かめる interactive demo"
    >
      <div class="docs-horizon-world">
        <div class="docs-horizon-floor" />
        <div class="docs-horizon-card" data-depth="far">
          far · z-40
        </div>
        <div class="docs-horizon-card" data-depth="mid">
          mid · z+30
        </div>
        <div class="docs-horizon-card" data-depth="near">
          near · z+90
        </div>
      </div>
      <div class="docs-horizon-line" />
      <div class="docs-horizon-reticle" />
      <div class="docs-horizon-readout">
        gaze <code>{gx().toFixed(0)}%</code> <code>{gy().toFixed(0)}%</code>
      </div>
    </div>
  )
}
