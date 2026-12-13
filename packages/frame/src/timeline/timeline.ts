import { respectsReducedMotion } from '../motion/reduced-motion'
import { bakeKeyframes, type Clip, type FlatClip, flattenClip } from './clip'

export interface TimelineOptions {
  /** 全体 (`t`: 0 → 1) の時間長 (ms) */
  duration: number
  /** `ClipPart.target` から要素を解決 (null / undefined なら skip) */
  resolve: (target: string) => Element | null | undefined
  /** CSS easing (省略時は linear) */
  easing?: string
  /** 初期 `t` (default 0) */
  t?: number
  onUpdate?: (t: number) => void
}

/** 単一時間軸 `t` ([0, 1]) で `Clip` 木を駆動する WAAPI コントローラ */
export interface Timeline {
  readonly t: number
  readonly clips: readonly FlatClip[]
  seek(t: number): void
  play(to: 0 | 1): Promise<void>
  stop(): void
  update(root: Clip, options?: Partial<Pick<TimelineOptions, 'duration' | 'easing'>>): void
  cancel(): void
}

const clamp01 = (v: number): number => Math.min(1, Math.max(0, v))

/** `Clip` 木の全 part を単一 duration の WAAPI Animation に焼き込んで統括する (`prefers-reduced-motion` 時は即 seek) */
export function createTimeline(root: Clip, options: TimelineOptions): Timeline {
  let duration = options.duration
  let easing = options.easing
  let t = clamp01(options.t ?? 0)
  let clips: FlatClip[] = []
  let anims: Animation[] = []
  let raf = 0
  let settle: (() => void) | undefined

  const notify = (): void => options.onUpdate?.(t)

  const build = (tree: Clip): void => {
    for (const a of anims) a.cancel()
    const flat = flattenClip(tree)
    clips = flat.clips
    anims = flat.parts.flatMap(({ part, start, end }) => {
      const el = options.resolve(part.target)
      if (!el) return []
      const frames = bakeKeyframes(part.a, part.b, start, end, part.easing ?? easing)
      const anim = el.animate(frames, { duration, fill: 'both' })
      anim.pause()
      anim.currentTime = t * duration
      return [anim]
    })
  }

  const stop = (): void => {
    if (typeof cancelAnimationFrame === 'function') cancelAnimationFrame(raf)
    for (const a of anims) {
      if (a.playState === 'running') a.pause()
    }
    settle?.()
    settle = undefined
  }

  const seek = (next: number): void => {
    stop()
    t = clamp01(next)
    for (const a of anims) {
      a.pause()
      a.currentTime = t * duration
    }
    notify()
  }

  const play = (to: 0 | 1): Promise<void> => {
    stop()
    if (t === to || anims.length === 0 || respectsReducedMotion()) {
      seek(to)
      return Promise.resolve()
    }
    const rate = to === 1 ? 1 : -1
    for (const a of anims) {
      a.playbackRate = rate
      a.play()
    }
    const head = anims[0] as Animation
    const tick = (): void => {
      t = clamp01(Number(head.currentTime ?? 0) / duration)
      notify()
      raf = requestAnimationFrame(tick)
    }
    if (typeof requestAnimationFrame === 'function') raf = requestAnimationFrame(tick)

    return new Promise<void>((resolve) => {
      let done = false
      const finish = (): void => {
        if (done) return
        done = true
        resolve()
      }
      settle = finish
      Promise.all(anims.map((a) => a.finished)).then(() => {
        if (done) return
        settle = undefined
        if (typeof cancelAnimationFrame === 'function') cancelAnimationFrame(raf)
        t = to
        notify()
        finish()
      }, finish)
    })
  }

  build(root)

  return {
    get t() {
      return t
    },
    get clips() {
      return clips
    },
    seek,
    play,
    stop,
    update(tree, next) {
      stop()
      if (next?.duration !== undefined) duration = next.duration
      if (next && 'easing' in next) easing = next.easing
      build(tree)
    },
    cancel() {
      stop()
      for (const a of anims) a.cancel()
      anims = []
    },
  }
}
