import { afterEach, beforeEach, describe, expect, it } from 'bun:test'
import { flip, measureRect } from './flip'
import { _resetReducedMotionCache } from './reduced-motion'

interface AnimateCall {
  keyframes: Keyframe[] | PropertyIndexedKeyframes | null
  options: KeyframeAnimationOptions | number | undefined
}

function spyAnimate(el: HTMLElement): { calls: AnimateCall[] } {
  const calls: AnimateCall[] = []
  el.animate = ((
    keyframes: Keyframe[] | PropertyIndexedKeyframes | null,
    options?: KeyframeAnimationOptions | number,
  ) => {
    calls.push({ keyframes, options })
    return { finished: Promise.resolve() } as Animation
  }) as HTMLElement['animate']
  return { calls }
}

describe('measureRect', () => {
  it('returns a DOMRect-like object', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const rect = measureRect(el)
    expect(rect).toBeDefined()
    expect(typeof rect.left).toBe('number')
    expect(typeof rect.top).toBe('number')
  })
})

describe('flip — basic invert + animate', () => {
  beforeEach(() => {
    _resetReducedMotionCache()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('calls animate with translate keyframe matching dx/dy', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    const prev = { left: 100, top: 50, width: 50, height: 50 } as DOMRect
    const result = flip(el, prev)

    expect(result).not.toBeNull()
    expect(calls.length).toBe(1)
    const keyframes = calls[0]!.keyframes as Keyframe[]
    expect(String(keyframes[0]!.transform)).toContain('translate(100px, 50px)')
    expect(String(keyframes[1]!.transform)).toContain('translate(0, 0)')
  })

  it('uses provided duration / easing', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    const prev = { left: 200, top: 0, width: 100, height: 100 } as DOMRect
    flip(el, prev, { duration: 400, easing: 'in-out' })

    const opts = calls[0]!.options as KeyframeAnimationOptions
    expect(opts.duration).toBe(400)
    expect(String(opts.easing)).toBe('cubic-bezier(0.4, 0, 0.2, 1)')
  })

  it('defaults to duration 220 + spring easing', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    flip(el, { left: 10, top: 0, width: 50, height: 50 } as DOMRect)

    const opts = calls[0]!.options as KeyframeAnimationOptions
    expect(opts.duration).toBe(220)
    expect(String(opts.easing)).toBe('cubic-bezier(0.2, 0.8, 0.2, 1)')
  })

  it('passes raw cubic-bezier easing through unchanged', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    const customEasing = 'cubic-bezier(0.123, 0.456, 0.789, 1)'
    flip(el, { left: 10, top: 0, width: 50, height: 50 } as DOMRect, {
      easing: customEasing,
    })

    const opts = calls[0]!.options as KeyframeAnimationOptions
    expect(opts.easing).toBe(customEasing)
  })

  it('returns null and does NOT call animate for no-op (rect identical)', () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    const _prev = { left: 0, top: 0, width: 0, height: 0 } as DOMRect
    const prevSame = { left: 0, top: 0, width: 100, height: 100 } as DOMRect
    Object.defineProperty(el, 'getBoundingClientRect', {
      value: () => prevSame,
      configurable: true,
    })
    const result = flip(el, prevSame)

    expect(result).toBeNull()
    expect(calls.length).toBe(0)
  })
})

describe('flip — reduced-motion short-circuit', () => {
  beforeEach(() => {
    _resetReducedMotionCache()
  })

  afterEach(() => {
    _resetReducedMotionCache()
    document.body.innerHTML = ''
  })

  it('returns null when prefers-reduced-motion: reduce', () => {
    const originalMM = window.matchMedia
    Object.defineProperty(window, 'matchMedia', {
      value: (query: string) => ({
        matches: query.includes('prefers-reduced-motion: reduce'),
        media: query,
        addEventListener: () => {},
        removeEventListener: () => {},
        addListener: () => {},
        removeListener: () => {},
        onchange: null,
        dispatchEvent: () => false,
      }),
      configurable: true,
    })

    const el = document.createElement('div')
    document.body.appendChild(el)
    const { calls } = spyAnimate(el)

    const result = flip(el, { left: 100, top: 0, width: 50, height: 50 } as DOMRect)

    expect(result).toBeNull()
    expect(calls.length).toBe(0)

    Object.defineProperty(window, 'matchMedia', {
      value: originalMM,
      configurable: true,
    })
  })
})

function withRect(el: HTMLElement, rect: Partial<DOMRect>): void {
  Object.defineProperty(el, 'getBoundingClientRect', {
    value: () => ({ left: 0, top: 0, width: 0, height: 0, ...rect }) as DOMRect,
    configurable: true,
  })
}

describe('flip — scale mode と基点 (anycreative.tech の dogfood で見つかった分)', () => {
  beforeEach(() => {
    _resetReducedMotionCache()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  const prev = { left: 100, top: 50, width: 200, height: 40 } as DOMRect
  const next = { left: 0, top: 0, width: 100, height: 20 }

  it("既定 ('xy') は左上の座標差で translate するので、基点を左上 (0 0) にする", () => {
    const el = document.createElement('div')
    withRect(el, next)
    const { calls } = spyAnimate(el)
    flip(el, prev)
    const keyframes = calls[0]!.keyframes as Keyframe[]
    expect(String(keyframes[0]!.transform)).toBe('translate(100px, 50px) scale(2, 2)')
    expect(keyframes[0]!.transformOrigin).toBe('0 0')
    expect(keyframes[1]!.transformOrigin).toBe('0 0')
  })

  it("'none' は scale せず、中心どうしを合わせる translate だけにする (文字が潰れない)", () => {
    const el = document.createElement('div')
    withRect(el, next)
    const { calls } = spyAnimate(el)
    flip(el, prev, { scale: 'none' })
    const keyframes = calls[0]!.keyframes as Keyframe[]
    expect(String(keyframes[0]!.transform)).toBe('translate(150px, 60px)')
    expect(String(keyframes[1]!.transform)).toBe('translate(0, 0)')
  })

  it("'uniform' は縦横同じ比率 (面積比の平方根) で、中心を基点に scale する", () => {
    const el = document.createElement('div')
    withRect(el, next)
    const { calls } = spyAnimate(el)
    flip(el, prev, { scale: 'uniform' })
    const keyframes = calls[0]!.keyframes as Keyframe[]
    expect(String(keyframes[0]!.transform)).toBe('translate(150px, 60px) scale(2)')
    expect(keyframes[0]!.transformOrigin).toBe('50% 50%')
  })

  it("'none' は中心が同じなら大きさが違っても動かさない (no-op)", () => {
    const el = document.createElement('div')
    withRect(el, { left: 50, top: 10, width: 100, height: 20 })
    const { calls } = spyAnimate(el)
    const result = flip(el, { left: 0, top: 0, width: 200, height: 40 } as DOMRect, {
      scale: 'none',
    })
    expect(result).toBeNull()
    expect(calls.length).toBe(0)
  })

  it("fill の既定は 'backwards' (終わった animation を要素に残さない)", () => {
    const el = document.createElement('div')
    withRect(el, next)
    const { calls } = spyAnimate(el)
    flip(el, prev)
    expect((calls[0]!.options as KeyframeAnimationOptions).fill).toBe('backwards')
  })
})
