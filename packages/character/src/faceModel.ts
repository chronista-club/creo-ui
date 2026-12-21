import type { AttentionState } from './attention'
import type { CharacterFaceLayout, MouthStyle } from './catalog'
import type { EmotionState } from './emotion'
import { type CUStyle, clamp01 } from './persona'

export interface EyeHighlight {
  x: number
  y: number
  size: number
  opacity: number
}

export interface EyeParams {
  size: number
  aspect: number
  tilt: number
  pupil: {
    size: number
    offsetX: number
    offsetY: number
    opacity: number
    softness: number
  }
  iris: {
    inner: string
    outer: string
    stop: number
    lowerGlow: number
  }
  highlight: EyeHighlight
  subHighlight: EyeHighlight
  lid: {
    cover: number
    lower: number
    lineColor: string
    lineWidth: number
  }
}

export interface EyeLayout {
  x: number
  y: number
  z: number
}

export interface MouthParams {
  style: MouthStyle
  size: number
  scale: number
  color: string
  curve: number
  open: number
}

export interface CheekParams {
  color: string
  opacity: number
  scaleX: number
  scaleY: number
}

export interface FaceParams {
  eye: EyeParams
  eyes: { left: Partial<EyeParams>; right: Partial<EyeParams> }
  layout: {
    left: EyeLayout
    right: EyeLayout
    mouth: EyeLayout
    cheekLeft: EyeLayout
    cheekRight: EyeLayout
  }
  mouth: MouthParams
  cheek: CheekParams
}

export function defaultFace(style: CUStyle, faceLayout?: CharacterFaceLayout): FaceParams {
  const left = faceLayout?.eyeLeft ?? { x: -0.12, y: 0.05, z: 0.85 }
  const right = faceLayout?.eyeRight ?? { x: 0.3, y: 0.05, z: 0.82 }
  const mouthPos = faceLayout?.mouthPosition ?? {
    x: (left.x + right.x) / 2,
    y: Math.min(left.y, right.y) - 0.13,
    z: Math.max(left.z, right.z),
  }
  const cheekLeft = faceLayout?.cheekLeft ?? {
    x: left.x - 0.1,
    y: left.y - 0.1,
    z: left.z - 0.03,
  }
  const cheekRight = faceLayout?.cheekRight ?? {
    x: right.x + 0.12,
    y: right.y - 0.1,
    z: right.z - 0.02,
  }

  return {
    eye: {
      size: style.eye.size,
      aspect: 1,
      tilt: 0,
      pupil: {
        size: style.eye.pupilSize,
        offsetX: 0,
        offsetY: -0.01,
        opacity: 1,
        softness: 0,
      },
      iris: {
        inner: style.eye.iris,
        outer: style.eye.pupil,
        stop: 0.7,
        lowerGlow: 0,
      },
      highlight: {
        x: -0.025,
        y: 0.025,
        size: 0.025,
        opacity: style.eye.highlightOpacity,
      },
      subHighlight: { x: 0.04, y: -0.04, size: 0.03, opacity: 0 },
      lid: { cover: 0, lower: 0, lineColor: style.mouth.color, lineWidth: 0.08 },
    },
    eyes: { left: {}, right: {} },
    layout: {
      left,
      right,
      mouth: mouthPos,
      cheekLeft,
      cheekRight,
    },
    mouth: {
      style: style.mouth.style,
      size: style.mouth.size,
      scale: 1,
      color: style.mouth.color,
      curve: 1,
      open: 0,
    },
    cheek: {
      color: style.cheek.color,
      opacity: style.cheek.opacity,
      scaleX: 0.18,
      scaleY: 0.12,
    },
  }
}

export type ExpressionName = 'default' | 'sleepy' | 'happy' | 'working'

interface ExpressionMultipliers {
  irisX: number
  irisY: number
  pupil: number
  pupilOpacity: number
  highlightOpacity: number
  mouth: number
}

const EXPRESSIONS: Record<ExpressionName, ExpressionMultipliers> = {
  default: {
    irisX: 1,
    irisY: 1,
    pupil: 1,
    pupilOpacity: 1,
    highlightOpacity: 1,
    mouth: 1,
  },
  sleepy: {
    irisX: 1,
    irisY: 0.3,
    pupil: 1,
    pupilOpacity: 0,
    highlightOpacity: 0,
    mouth: 0.8,
  },
  happy: {
    irisX: 1.1,
    irisY: 1,
    pupil: 1.2,
    pupilOpacity: 1,
    highlightOpacity: 1,
    mouth: 1.4,
  },
  working: {
    irisX: 0.9,
    irisY: 1.1,
    pupil: 0.7,
    pupilOpacity: 1,
    highlightOpacity: 1,
    mouth: 0.6,
  },
}

export function expressionFace(name: ExpressionName, base: FaceParams): FaceParams {
  const m = EXPRESSIONS[name]
  return {
    ...base,
    eye: {
      ...base.eye,
      size: base.eye.size * m.irisX,
      aspect: (base.eye.aspect * m.irisY) / m.irisX,
      pupil: {
        ...base.eye.pupil,
        size: base.eye.pupil.size * m.pupil,
        opacity: base.eye.pupil.opacity * m.pupilOpacity,
      },
      highlight: {
        ...base.eye.highlight,
        opacity: base.eye.highlight.opacity * m.highlightOpacity,
      },
    },
    mouth: { ...base.mouth, scale: base.mouth.scale * m.mouth },
  }
}

function lerp(a: number, b: number, t: number): number {
  return a * (1 - t) + b * t
}

function blendValue<T>(a: T, b: T, t: number): T {
  if (typeof a === 'number' && typeof b === 'number') {
    return lerp(a, b, t) as T
  }
  if (a && b && typeof a === 'object' && typeof b === 'object') {
    const out: Record<string, unknown> = {}
    for (const k of Object.keys(a as object)) {
      out[k] = blendValue((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k], t)
    }
    return out as T
  }
  return t < 0.5 ? a : b
}

export function blendFace(a: FaceParams, b: FaceParams, t: number): FaceParams {
  return blendValue(a, b, Math.max(0, Math.min(1, t)))
}

export function deriveEmotionalFace(
  base: FaceParams,
  emotion: EmotionState['current'],
  attention: AttentionState,
): FaceParams {
  // kimochi: しょんぼり (0) ↔ うれしい (1) -> 口の曲がり・ほっぺの明るさ・下まぶたの微笑み
  const joyDelta = (emotion.kimochi - 0.5) * 2 // [-1, 1]
  // tension: まったり (0) ↔ わくわく (1) -> まぶたの開き・ハイライトの輝き
  const energyDelta = (emotion.tension - 0.5) * 2 // [-1, 1]
  // natsuki: ひとりの時間 (0) ↔ こっち向き (1) -> 瞳孔の大きさ
  const openDelta = (emotion.natsuki - 0.5) * 2 // [-1, 1]

  const sleepyCover = energyDelta < -0.15 ? Math.min(0.65, (-energyDelta - 0.15) * 0.55) : 0
  const smileLowerLid = joyDelta > 0.2 ? (joyDelta - 0.2) * 0.22 : 0
  const shyBlush = attention.mode === 'shy' ? 0.22 : attention.mode === 'greet' ? 0.12 : 0
  const greetOpen = attention.mode === 'greet' ? 0.25 : Math.max(0, joyDelta * 0.18)

  const pupilScale = 1 + openDelta * 0.16 + (attention.mode === 'greet' ? 0.08 : 0)
  const mouthCurve = Math.max(0.35, 1 + joyDelta * 0.45 + (attention.mode === 'shy' ? 0.1 : 0))
  const mouthScale = 1 + joyDelta * 0.18

  return {
    ...base,
    eye: {
      ...base.eye,
      aspect: Math.max(0.45, 1 + energyDelta * 0.12),
      tilt: attention.mode === 'shy' ? -0.08 : joyDelta * 0.04,
      pupil: {
        ...base.eye.pupil,
        size: base.eye.pupil.size * pupilScale,
      },
      iris: {
        ...base.eye.iris,
        lowerGlow: clamp01(Math.max(0, joyDelta * 0.6)),
      },
      highlight: {
        ...base.eye.highlight,
        opacity: clamp01(base.eye.highlight.opacity * (0.85 + Math.max(0, energyDelta) * 0.2)),
      },
      lid: {
        ...base.eye.lid,
        cover: clamp01(Math.max(base.eye.lid.cover, sleepyCover)),
        lower: clamp01(base.eye.lid.lower + smileLowerLid + (attention.mode === 'shy' ? 0.12 : 0)),
      },
    },
    mouth: {
      ...base.mouth,
      curve: mouthCurve,
      scale: mouthScale,
      open: clamp01(greetOpen),
    },
    cheek: {
      ...base.cheek,
      opacity: clamp01(base.cheek.opacity * (0.75 + emotion.kimochi * 0.6) + shyBlush),
    },
  }
}

export function resolveEye(face: FaceParams, side: 'left' | 'right'): EyeParams {
  const o = face.eyes[side]
  return {
    ...face.eye,
    ...o,
    pupil: { ...face.eye.pupil, ...o.pupil },
    iris: { ...face.eye.iris, ...o.iris },
    highlight: { ...face.eye.highlight, ...o.highlight },
    subHighlight: { ...face.eye.subHighlight, ...o.subHighlight },
    lid: { ...face.eye.lid, ...o.lid },
  }
}

export function drawEye(c: CanvasRenderingContext2D, size: number, eye: EyeParams): void {
  c.clearRect(0, 0, size, size)
  const cx = size / 2
  const cy = size / 2
  const r = size * 0.42

  if (eye.lid.cover >= 1) {
    c.strokeStyle = eye.lid.lineColor
    c.lineWidth = size * eye.lid.lineWidth
    c.lineCap = 'round'
    c.beginPath()
    c.arc(cx, cy, size * 0.25, 0.1 * Math.PI, 0.9 * Math.PI)
    c.stroke()
    return
  }

  const grad = c.createRadialGradient(cx, cy, r * 0.1, cx, cy, r)
  grad.addColorStop(0, eye.iris.inner)
  grad.addColorStop(eye.iris.stop, eye.iris.outer)
  grad.addColorStop(1, eye.iris.outer)
  c.beginPath()
  c.arc(cx, cy, r, 0, Math.PI * 2)
  c.fillStyle = grad
  c.fill()

  if (eye.iris.lowerGlow > 0) {
    const g = c.createRadialGradient(cx, cy + r * 0.5, 0, cx, cy + r * 0.5, r)
    g.addColorStop(0, `rgba(255,255,255,${0.35 * eye.iris.lowerGlow})`)
    g.addColorStop(1, 'rgba(255,255,255,0)')
    c.beginPath()
    c.arc(cx, cy, r, 0, Math.PI * 2)
    c.fillStyle = g
    c.fill()
  }

  if (eye.lid.cover > 0 || eye.lid.lower > 0) {
    const top = cy - r + eye.lid.cover * 2 * r
    const bottom = cy + r - eye.lid.lower * 2 * r
    c.save()
    c.globalCompositeOperation = 'destination-out'
    c.fillStyle = '#000'
    if (eye.lid.cover > 0) c.fillRect(0, 0, size, top)
    if (eye.lid.lower > 0) c.fillRect(0, bottom, size, size - bottom)
    c.restore()
    c.strokeStyle = eye.lid.lineColor
    c.lineWidth = size * eye.lid.lineWidth * 0.6
    c.lineCap = 'round'
    if (eye.lid.cover > 0) {
      const half = Math.sqrt(Math.max(0, r * r - (top - cy) ** 2))
      c.beginPath()
      c.moveTo(cx - half, top)
      c.lineTo(cx + half, top)
      c.stroke()
    }
    if (eye.lid.lower > 0) {
      const half = Math.sqrt(Math.max(0, r * r - (bottom - cy) ** 2))
      c.beginPath()
      c.moveTo(cx - half, bottom)
      c.lineTo(cx + half, bottom)
      c.stroke()
    }
  }
}

export function drawPupil(
  c: CanvasRenderingContext2D,
  size: number,
  color: string,
  softness: number,
): void {
  c.clearRect(0, 0, size, size)
  const cx = size / 2
  const r = size * 0.35
  if (softness <= 0) {
    c.beginPath()
    c.arc(cx, cx, r, 0, Math.PI * 2)
    c.fillStyle = color
    c.fill()
    return
  }
  const g = c.createRadialGradient(cx, cx, r * (1 - softness), cx, cx, r)
  g.addColorStop(0, color)
  g.addColorStop(1, 'rgba(0,0,0,0)')
  c.beginPath()
  c.arc(cx, cx, r, 0, Math.PI * 2)
  c.fillStyle = g
  c.fill()
}

export function drawHighlight(c: CanvasRenderingContext2D, size: number): void {
  c.clearRect(0, 0, size, size)
  const cx = size / 2
  const grad = c.createRadialGradient(cx, cx, 0, cx, cx, size * 0.4)
  grad.addColorStop(0, 'rgba(255,255,255,0.95)')
  grad.addColorStop(1, 'rgba(255,255,255,0)')
  c.beginPath()
  c.arc(cx, cx, size * 0.4, 0, Math.PI * 2)
  c.fillStyle = grad
  c.fill()
}

export function drawMouth(c: CanvasRenderingContext2D, size: number, mouth: MouthParams): void {
  c.clearRect(0, 0, size, size)
  const cx = size / 2
  const cy = size / 2
  c.strokeStyle = mouth.color
  c.fillStyle = mouth.color
  c.lineCap = 'round'
  c.lineJoin = 'round'
  switch (mouth.style) {
    case 'smile': {
      const radius = size * 0.22 * mouth.curve
      c.lineWidth = size * 0.08
      c.beginPath()
      c.arc(cx, cy - size * 0.1, radius, 0.15 * Math.PI, 0.85 * Math.PI)
      if (mouth.open > 0) {
        c.save()
        c.globalAlpha = mouth.open
        c.fill()
        c.restore()
      }
      c.stroke()
      break
    }
    case 'cat':
      c.lineWidth = size * 0.07
      c.beginPath()
      c.moveTo(cx - size * 0.22, cy - size * 0.05)
      c.quadraticCurveTo(cx - size * 0.08, cy + size * 0.2, cx, cy)
      c.quadraticCurveTo(cx + size * 0.08, cy + size * 0.2, cx + size * 0.22, cy - size * 0.05)
      c.stroke()
      break
    case 'line':
      c.lineWidth = size * 0.07
      c.beginPath()
      c.moveTo(cx - size * 0.15, cy)
      c.lineTo(cx + size * 0.15, cy)
      c.stroke()
      break
    default:
      c.beginPath()
      c.arc(cx, cy, size * 0.12, 0, Math.PI * 2)
      c.fill()
  }
}

export function drawCheek(c: CanvasRenderingContext2D, size: number, color: string): void {
  c.clearRect(0, 0, size, size)
  c.beginPath()
  c.arc(size / 2, size / 2, size / 2 - 2, 0, Math.PI * 2)
  c.fillStyle = color
  c.fill()
}
