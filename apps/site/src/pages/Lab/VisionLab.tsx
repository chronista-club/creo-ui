import { FrameProvider, useFrame } from '@chronista-club/creo-ui-frame'
import { useGesture, useHandPinch, VisionProvider, type VisionSource } from 'creo-ui-vision'
import { createMockSource } from 'creo-ui-vision/mock'
import { createEffect, createSignal, For, onCleanup, Show } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'
import { FrameStage } from './FrameStage'
import { dashboardFrame, readingFrame } from './frames'

export default function VisionLab() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Lab</p>
        <h1>Vision input — gesture / camera lab</h1>
        <p class="docs-page-lead">
          <code>creo-ui-vision</code> の gesture / hand-tracking を mock と実 webcam で試す area
          です。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">Gesture-driven Frame morph (Phase 4 mock)</h2>
        <p class="docs-page-helper">
          <code>creo-ui-vision</code> の <strong>mock source</strong> (wave pattern) →{' '}
          <code>useGesture('wave')</code> → <code>setFrame(next)</code> の binding です。実 webcam
          は使わず synthetic 信号で実演します。<code>HandPinch</code> 位置も mock で円周運動します。
          → <A href="/concepts/editor-mode">Editor Mode</A> 経由で keyboard / mouse / gesture / MCP
          の 4 経路を統合しています。
        </p>
        <VisionFrameDemo />
      </section>

      <section>
        <h2 class="docs-section-title">Camera probe (diagnostic)</h2>
        <p class="docs-page-helper">
          VP / browser が公開している camera の一覧、取得 stream の解像度、preview 映像、MediaPipe
          asset の load 履歴を画面に直接表示します。visionOS Safari で「hand が検出されない」等の
          partial-α 観察時に、persona camera 経由か / 解像度が model 想定と外れているか / model load
          が完了しているかを切り分けられます。
        </p>
        <CameraProbe />
      </section>

      <section>
        <h2 class="docs-section-title">Real MediaPipe demo (Phase 4.5 + P-5 spatial morph)</h2>
        <p class="docs-page-helper">
          実 webcam + <code>createMediaPipeSource()</code> での hand tracking です。{' '}
          <strong>opt-in</strong> のため、enable button を押した時点で permission request +
          MediaPipe Tasks Web SDK (~3MB) を lazy load します。🤏 indicator が{' '}
          <strong>本物の手</strong> の pinch 位置に追従し、<strong>左で pinch</strong> → dashboard、
          <strong>右で pinch</strong> → reading frame に morph します (空間意味付き trigger、V-6
          user-space coords)。中央帯 (x=0.4〜0.6) は <strong>dead-band</strong>{' '}
          で意図しない切替を防止します。raw frame は on-device に閉じ (V-4 不変条件)、jitter は
          One-Euro Filter で平滑化済です (default)。
        </p>
        <p class="docs-page-helper">
          <strong>Target environments (CV-8)</strong>: この demo は{' '}
          <strong>Mac / Windows / Linux の desktop browser</strong> 向けです。hand tracking を mouse
          / keyboard と並ぶ <strong>UI input modality の一つ</strong> として使う想定です。{' '}
          <strong>Vision Pro Safari では動きません</strong> — OS が eye+pinch を pointer event
          として透過提供しているため、VP page では <code>creo-ui-vision</code> を import せず Frame
          system + 通常 <code>onClick</code> で同じ UX が成立します (
          <A href="/concepts/frame-system">Frame system</A> 参照、vision-cross-platform.md §10 Phase
          A observation log)。
        </p>
        <RealMediaPipeDemo />
      </section>
    </>
  )
}

function VisionFrameDemo() {
  const source = createMockSource({ pattern: 'wave', interval: 4000 })

  return (
    <VisionProvider source={source} autoStart={true}>
      <FrameProvider frames={[dashboardFrame, readingFrame]} initial="dashboard">
        <GestureBridge />
        <div class="docs-vision-frame-stage">
          <FrameStage />
          <PinchIndicator />
          <VisionStatus />
        </div>
      </FrameProvider>
    </VisionProvider>
  )
}

function GestureBridge() {
  const { setFrame, currentFrameId } = useFrame()

  useGesture((event) => {
    if (event.type === 'wave') {
      setFrame(currentFrameId() === 'dashboard' ? 'reading' : 'dashboard')
    }
  })

  return null
}

function PinchIndicator() {
  const pinch = useHandPinch()
  return (
    <Show when={pinch()}>
      <div
        class="docs-pinch-indicator"
        data-active={pinch()?.active}
        style={{
          left: `${(pinch()?.x ?? 0) * 100}%`,
          top: `${(pinch()?.y ?? 0) * 100}%`,
        }}
        aria-hidden="true"
      >
        {pinch()?.active ? '🤏' : '👋'}
      </div>
    </Show>
  )
}

function VisionStatus() {
  return (
    <div class="docs-vision-status">
      <span class="docs-vision-status-dot" data-active="true" />
      Mock source (wave / orbit) — 4s 周期で frame 切替
    </div>
  )
}

function RealMediaPipeDemo() {
  const [enabled, setEnabled] = createSignal(false)
  const [source, setSource] = createSignal<VisionSource | null>(null)
  const [error, setError] = createSignal<string | null>(null)
  const [loading, setLoading] = createSignal(false)
  const [delegate, setDelegate] = createSignal<'GPU' | 'CPU'>('GPU')

  const enable = async (): Promise<void> => {
    setLoading(true)
    setError(null)
    try {
      const { createMediaPipeSource } = await import('creo-ui-vision/mediapipe')
      const realSource = await createMediaPipeSource({
        camera: 'user',
        models: ['hand'],
        delegate: delegate(),
      })
      setSource(realSource)
      setEnabled(true)
    } catch (err) {
      setError(formatVisionError(err))
    } finally {
      setLoading(false)
    }
  }

  const disable = (): void => {
    source()?.stop()
    setSource(null)
    setEnabled(false)
  }

  return (
    <div class="docs-mediapipe-frame">
      <Show when={!enabled()}>
        <div class="cu-col cu-gap-s docs-mediapipe-prompt">
          <h3 class="docs-mediapipe-prompt-title">Webcam を有効化</h3>
          <ul class="docs-bullet-list">
            <li>カメラへのアクセス許可を求めます (browser native dialog)</li>
            <li>MediaPipe Tasks Web SDK (~3MB) を jsDelivr CDN から lazy load します</li>
            <li>HandLandmarker を初期化して inference loop を開始します</li>
            <li>Raw frame は on-device に閉じます (V-4 contract)</li>
          </ul>
          <fieldset class="docs-mediapipe-delegate">
            <legend>Inference delegate</legend>
            <label>
              <input
                type="radio"
                name="mediapipe-delegate"
                value="GPU"
                checked={delegate() === 'GPU'}
                onChange={() => setDelegate('GPU')}
              />
              <span>
                <strong>GPU</strong> (default、 WebGL 経由で高速)
              </span>
            </label>
            <label>
              <input
                type="radio"
                name="mediapipe-delegate"
                value="CPU"
                checked={delegate() === 'CPU'}
                onChange={() => setDelegate('CPU')}
              />
              <span>
                <strong>CPU</strong> (visionOS Safari の WebGL 互換性が 怪しい時の fallback、 slower
                だが確実)
              </span>
            </label>
          </fieldset>
          <button
            type="button"
            class="creo-btn"
            data-variant="primary"
            disabled={loading()}
            onClick={() => void enable()}
          >
            {loading() ? 'Loading MediaPipe...' : `Enable webcam (${delegate()})`}
          </button>
          <Show when={error()}>
            <p class="docs-mediapipe-error">
              <strong>Error:</strong> {error()}
            </p>
          </Show>
        </div>
      </Show>
      <Show when={enabled() && source()}>
        <VisionProvider source={source() as VisionSource} autoStart={true}>
          <FrameProvider frames={[dashboardFrame, readingFrame]} initial="dashboard">
            <SpatialPinchBridge />
            <div class="docs-vision-frame-stage">
              <SpatialPinchZones />
              <FrameStage />
              <PinchIndicator />
              <RealVisionStatus onDisable={disable} />
            </div>
          </FrameProvider>
        </VisionProvider>
      </Show>
    </div>
  )
}

// MediaPipe (Emscripten) は WASM/script 読込失敗時に Error ではなく Event で reject する
function formatVisionError(err: unknown): string {
  if (err instanceof Error) return err.message
  if (typeof Event !== 'undefined' && err instanceof Event) {
    const target = (err as Event).target as HTMLElement | null
    const targetTag = target?.tagName?.toLowerCase() ?? 'unknown'
    const src =
      (target as unknown as { src?: string })?.src ??
      (target as unknown as { href?: string })?.href ??
      null
    if (src) return `Failed to load resource (${targetTag}): ${src}`
    return `${(err as Event).type} event from <${targetTag}> (likely network / CDN / CORS failure)`
  }
  if (typeof err === 'object' && err !== null) {
    try {
      return JSON.stringify(err)
    } catch {
      return Object.prototype.toString.call(err)
    }
  }
  return String(err)
}

function SpatialPinchBridge() {
  const pinch = useHandPinch()
  const { setFrame } = useFrame()
  let prevActive = false

  createEffect(
    () => pinch(),
    (p) => {
      const cur = p?.active ?? false
      if (cur && !prevActive) {
        const x = p?.x
        if (x !== undefined) {
          if (x < 0.4) setFrame('dashboard')
          else if (x > 0.6) setFrame('reading')
        }
      }
      prevActive = cur
    },
  )

  return null
}

function SpatialPinchZones() {
  const pinch = useHandPinch()
  const x = (): number | null => pinch()?.x ?? null
  const inLeft = (): boolean => {
    const v = x()
    return v !== null && v < 0.4
  }
  const inRight = (): boolean => {
    const v = x()
    return v !== null && v > 0.6
  }

  return (
    <>
      <div class="docs-pinch-zone" data-side="left" data-active={inLeft()} aria-hidden="true">
        <span class="docs-pinch-zone-label">→ dashboard</span>
      </div>
      <div class="docs-pinch-zone" data-side="right" data-active={inRight()} aria-hidden="true">
        <span class="docs-pinch-zone-label">→ reading</span>
      </div>
    </>
  )
}

interface VideoInputSummary {
  deviceId: string
  label: string
}

interface AssetLoadSummary {
  name: string
  transferSize: number
  encodedBodySize: number
  duration: number
}

function CameraProbe() {
  const [devices, setDevices] = createSignal<VideoInputSummary[] | null>(null)
  const [trackSettings, setTrackSettings] = createSignal<MediaTrackSettings | null>(null)
  const [trackLabel, setTrackLabel] = createSignal<string | null>(null)
  const [error, setError] = createSignal<string | null>(null)
  const [previewStream, setPreviewStream] = createSignal<MediaStream | null>(null)
  const [loading, setLoading] = createSignal(false)
  const [assetLoads, setAssetLoads] = createSignal<AssetLoadSummary[] | null>(null)
  let videoEl: HTMLVideoElement | undefined

  const stopPreview = (): void => {
    const tracks = previewStream()?.getTracks()
    if (tracks) {
      for (const t of tracks) t.stop()
    }
    setPreviewStream(null)
    if (videoEl) videoEl.srcObject = null
  }

  // visionOS Safari は 2 回目以降の facingMode 指定で OverconstrainedError を返すことがあるため段階的に緩和
  const probe = async (): Promise<void> => {
    setLoading(true)
    setError(null)
    stopPreview()

    const attempts: Array<{ name: string; constraints: MediaStreamConstraints }> = [
      { name: 'facingMode user', constraints: { video: { facingMode: 'user' } } },
      { name: 'video: true', constraints: { video: true } },
    ]

    let stream: MediaStream | null = null
    const errors: string[] = []
    for (const attempt of attempts) {
      try {
        stream = await navigator.mediaDevices.getUserMedia(attempt.constraints)
        if (stream) break
      } catch (err) {
        errors.push(`[${attempt.name}] ${formatVisionError(err)}`)
      }
    }

    if (!stream) {
      try {
        const all = await navigator.mediaDevices.enumerateDevices()
        const firstVideo = all.find((d) => d.kind === 'videoinput')
        if (firstVideo?.deviceId) {
          stream = await navigator.mediaDevices.getUserMedia({
            video: { deviceId: { exact: firstVideo.deviceId } },
          })
        } else {
          errors.push('[deviceId] no videoinput found via enumerateDevices')
        }
      } catch (err) {
        errors.push(`[deviceId exact] ${formatVisionError(err)}`)
      }
    }

    if (!stream) {
      setError(`All probe attempts failed:\n${errors.join('\n')}`)
      setLoading(false)
      return
    }

    try {
      setPreviewStream(stream)
      const track = stream.getVideoTracks()[0]
      if (track) {
        setTrackSettings(track.getSettings())
        setTrackLabel(track.label || '(no label)')
      }
      const all = await navigator.mediaDevices.enumerateDevices()
      const videoInputs = all
        .filter((d) => d.kind === 'videoinput')
        .map((d) => ({
          deviceId: d.deviceId.slice(0, 16),
          label: d.label || '(no label)',
        }))
      setDevices(videoInputs)
      const entries = performance.getEntriesByType('resource') as PerformanceResourceTiming[]
      const mp = entries
        .filter((e) => /tasks-vision|mediapipe|landmarker|wasm|jsdelivr/i.test(e.name))
        .map((e) => ({
          name: e.name.length > 70 ? `…${e.name.slice(-70)}` : e.name,
          transferSize: e.transferSize,
          encodedBodySize: e.encodedBodySize,
          duration: Math.round(e.duration),
        }))
      setAssetLoads(mp)
      requestAnimationFrame(() => {
        if (videoEl && stream) {
          videoEl.srcObject = stream
          videoEl.play().catch(() => {
            // ignore
          })
        }
      })
    } catch (err) {
      setError(formatVisionError(err))
    } finally {
      setLoading(false)
    }
  }

  onCleanup(stopPreview)

  return (
    <div class="docs-camera-probe">
      <div class="cu-row cu-gap-s docs-camera-probe-controls">
        <button
          type="button"
          class="creo-btn"
          data-variant="secondary"
          disabled={loading()}
          onClick={() => void probe()}
        >
          {loading() ? 'Probing...' : 'Probe cameras'}
        </button>
        <Show when={previewStream()}>
          <button
            type="button"
            class="creo-btn"
            data-variant="ghost"
            data-size="s"
            onClick={stopPreview}
          >
            Stop preview
          </button>
        </Show>
      </div>
      <Show when={error()}>
        <pre class="docs-mediapipe-error">
          <strong>Probe error:</strong>
          {'\n'}
          {error()}
        </pre>
      </Show>
      <video
        ref={(el) => {
          videoEl = el
        }}
        class="docs-camera-probe-video"
        data-active={previewStream() !== null}
        autoplay
        muted
        playsinline
      />
      <Show when={trackSettings()}>
        <div class="cu-col cu-gap-xs docs-camera-probe-stats">
          <h4>Active video track</h4>
          <p class="docs-camera-probe-stat-line">
            <strong>label:</strong> <code>{trackLabel()}</code>
          </p>
          <p class="docs-camera-probe-stat-line">
            <strong>resolution:</strong>{' '}
            <code>
              {trackSettings()?.width ?? '?'}×{trackSettings()?.height ?? '?'}
            </code>
            {' · '}
            <strong>frameRate:</strong>{' '}
            <code>{trackSettings()?.frameRate?.toFixed(0) ?? '?'} fps</code>
          </p>
          <p class="docs-camera-probe-stat-line">
            <strong>facingMode:</strong> <code>{trackSettings()?.facingMode ?? '(none)'}</code>
            {' · '}
            <strong>aspectRatio:</strong>{' '}
            <code>{trackSettings()?.aspectRatio?.toFixed(3) ?? '?'}</code>
          </p>
          <details class="docs-camera-probe-details">
            <summary>raw settings</summary>
            <CodeBlock code={JSON.stringify(trackSettings(), null, 2)} />
          </details>
        </div>
      </Show>
      <Show when={devices()}>
        <div class="cu-col cu-gap-xs docs-camera-probe-stats">
          <h4>Available video inputs ({devices()?.length})</h4>
          <ul class="docs-bullet-list">
            <For each={devices()}>
              {(d) => (
                <li>
                  <code>{d.label}</code> <small>({d.deviceId}…)</small>
                </li>
              )}
            </For>
          </ul>
        </div>
      </Show>
      <Show when={assetLoads()}>
        <div class="cu-col cu-gap-xs docs-camera-probe-stats">
          <h4>MediaPipe asset loads ({assetLoads()?.length})</h4>
          <Show when={assetLoads()?.length === 0}>
            <p class="docs-page-helper">
              MediaPipe asset 履歴はありません。Real MediaPipe demo を一度 Enable すると fetched
              履歴が表示されます。
            </p>
          </Show>
          <ul class="docs-bullet-list">
            <For each={assetLoads()}>
              {(e) => (
                <li>
                  <code>{e.name}</code>
                  <br />
                  <small>
                    transfer: {e.transferSize}B (decoded {e.encodedBodySize}B) · {e.duration}ms
                  </small>
                </li>
              )}
            </For>
          </ul>
        </div>
      </Show>
    </div>
  )
}

function RealVisionStatus(props: { onDisable: () => void }) {
  const pinch = useHandPinch()
  return (
    <div class="docs-vision-status">
      <span class="docs-vision-status-dot" data-active="true" />
      <span>
        Real MediaPipe — pinch <strong>{pinch()?.active ? 'YES' : 'no'}</strong>
        {pinch()
          ? ` · x=${pinch()?.x.toFixed(2)} y=${pinch()?.y.toFixed(2)}`
          : ' · waiting for hand'}
      </span>
      <button
        type="button"
        class="creo-btn"
        data-variant="ghost"
        data-size="s"
        onClick={props.onDisable}
      >
        Stop
      </button>
    </div>
  )
}
