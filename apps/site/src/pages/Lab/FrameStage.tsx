import { FrameSlot, useFrame } from '@chronista-club/creo-ui-frame'

/** Shared 2-frame (`dashboard` / `reading`) stage used across Frame and Vision labs. */
export function FrameStage() {
  const { setFrame, currentFrameId } = useFrame()

  return (
    <div>
      <div class="cu-row cu-center cu-gap-s docs-frame-controls">
        <button
          type="button"
          class="creo-btn"
          data-variant={currentFrameId() === 'dashboard' ? 'primary' : 'secondary'}
          onClick={() => setFrame('dashboard')}
        >
          dashboard
        </button>
        <button
          type="button"
          class="creo-btn"
          data-variant={currentFrameId() === 'reading' ? 'primary' : 'secondary'}
          onClick={() => setFrame('reading')}
        >
          reading
        </button>
        <span class="docs-frame-current">
          current: <code>{currentFrameId()}</code>
        </span>
      </div>
      <div class="docs-frame-stage">
        <FrameSlot name="hero">
          <div class="docs-frame-slot-card" data-slot="hero">
            <span class="docs-frame-slot-label">HERO</span>
            <p>Title / page entrance</p>
          </div>
        </FrameSlot>
        <FrameSlot name="sidebar">
          <div class="docs-frame-slot-card" data-slot="sidebar">
            <span class="docs-frame-slot-label">SIDEBAR</span>
            <p>Nav / source</p>
          </div>
        </FrameSlot>
        <FrameSlot name="main">
          <div class="docs-frame-slot-card" data-slot="main">
            <span class="docs-frame-slot-label">MAIN</span>
            <p>Content / focus</p>
          </div>
        </FrameSlot>
      </div>
    </div>
  )
}
