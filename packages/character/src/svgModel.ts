import type { CharacterPartRole, CharacterType } from './catalog'
import type { ComposedCharacterFrame } from './composer'
import { defaultFace, type FaceParams, resolveEye } from './faceModel'
import type { CreoPersona } from './persona'

export interface SvgPartShape {
  id: string
  cx: number
  cy: number
  rx: number
  ry: number
  fill: string
  opacity: number
  rotateDeg?: number
  z: number
}

export interface SvgEyeShape {
  side: 'left' | 'right'
  cx: number
  cy: number
  rx: number
  ry: number
  irisColor: string
  pupilCx: number
  pupilCy: number
  pupilR: number
  pupilColor: string
  highlightCx: number
  highlightCy: number
  highlightR: number
  highlightOpacity: number
  closed: boolean
  lidColor: string
}

export interface CharacterSvgModel {
  viewBox: string
  title: string
  parts: readonly SvgPartShape[]
  cheeks: readonly {
    cx: number
    cy: number
    rx: number
    ry: number
    fill: string
    opacity: number
  }[]
  eyes: readonly SvgEyeShape[]
  mouth: {
    d: string
    stroke: string
    fill: string
    strokeWidth: number
    isDot: boolean
    cx: number
    cy: number
    r: number
  }
}

export function lightenHex(hex: string, amount = 0.14): string {
  if (!/^#[0-9a-fA-F]{6}$/.test(hex)) return hex
  const num = Number.parseInt(hex.slice(1), 16)
  const r = (num >> 16) & 0xff
  const g = (num >> 8) & 0xff
  const b = num & 0xff
  const lift = (c: number) => Math.min(255, Math.round(c + (255 - c) * amount))
  return `#${[lift(r), lift(g), lift(b)].map((v) => v.toString(16).padStart(2, '0')).join('')}`
}

export function resolvePartRoleColor(
  role: CharacterPartRole,
  persona: CreoPersona,
  characterType?: CharacterType,
): string {
  switch (role) {
    case 'body':
      return persona.style.cloud.body
    case 'face':
      return persona.style.cloud.face
    case 'back':
    case 'tail':
      return persona.style.cloud.back
    case 'back-light':
      return lightenHex(persona.style.cloud.back, 0.2)
    case 'accent':
      return (
        persona.style.accent ?? characterType?.defaultPalette.accent ?? persona.style.cheek.color
      )
  }
}

const SVG_CENTER_X = 100
const SVG_CENTER_Y = 100
const SVG_UNIT = 52

function toSvgX(x: number): number {
  return Number((SVG_CENTER_X + x * SVG_UNIT).toFixed(2))
}

function toSvgY(y: number): number {
  return Number((SVG_CENTER_Y - y * SVG_UNIT).toFixed(2))
}

function buildMouthPath(face: FaceParams, gazeX: number): CharacterSvgModel['mouth'] {
  const cx = toSvgX(face.layout.mouth.x + gazeX * 0.35)
  const cy = toSvgY(face.layout.mouth.y)
  const s = face.mouth.size * face.mouth.scale * SVG_UNIT * 0.45
  const strokeWidth = Number(Math.max(1.8, s * 0.22).toFixed(2))
  const color = face.mouth.color

  if (face.mouth.style === 'dot') {
    return {
      d: '',
      stroke: 'none',
      fill: color,
      strokeWidth: 0,
      isDot: true,
      cx,
      cy,
      r: Number(Math.max(2, s * 0.28).toFixed(2)),
    }
  }

  if (face.mouth.style === 'line') {
    const half = Number((s * 0.55).toFixed(2))
    return {
      d: `M ${(cx - half).toFixed(2)} ${cy.toFixed(2)} L ${(cx + half).toFixed(2)} ${cy.toFixed(2)}`,
      stroke: color,
      fill: 'none',
      strokeWidth,
      isDot: false,
      cx,
      cy,
      r: 0,
    }
  }

  if (face.mouth.style === 'cat') {
    const w = s * 0.75
    const dip = s * 0.42
    const d = [
      `M ${(cx - w).toFixed(2)} ${(cy - dip * 0.2).toFixed(2)}`,
      `Q ${(cx - w * 0.45).toFixed(2)} ${(cy + dip).toFixed(2)} ${cx.toFixed(2)} ${cy.toFixed(2)}`,
      `Q ${(cx + w * 0.45).toFixed(2)} ${(cy + dip).toFixed(2)} ${(cx + w).toFixed(2)} ${(cy - dip * 0.2).toFixed(2)}`,
    ].join(' ')
    return {
      d,
      stroke: color,
      fill: 'none',
      strokeWidth,
      isDot: false,
      cx,
      cy,
      r: 0,
    }
  }

  // smile
  const w = s * 0.65
  const bend = s * 0.5 * face.mouth.curve
  const d = `M ${(cx - w).toFixed(2)} ${(cy - bend * 0.2).toFixed(2)} Q ${cx.toFixed(2)} ${(cy + bend).toFixed(2)} ${(cx + w).toFixed(2)} ${(cy - bend * 0.2).toFixed(2)}`
  return {
    d,
    stroke: color,
    fill: face.mouth.open > 0.15 ? color : 'none',
    strokeWidth,
    isDot: false,
    cx,
    cy,
    r: 0,
  }
}

export function buildCharacterSvgModel(
  persona: CreoPersona,
  characterType: CharacterType,
  frame?: ComposedCharacterFrame,
): CharacterSvgModel {
  const spread = characterType.cloud ? Math.min(1.15, characterType.cloud.spread * 0.8) : 1
  const sizeMul = characterType.cloud ? Math.min(1.15, characterType.cloud.size * 0.82) : 1
  const face = frame?.face ?? defaultFace(persona.style, characterType.faceLayout)
  const gazeX = frame?.gazeX ?? 0
  const gazeY = frame?.gazeY ?? 0
  const lidCover = frame?.lidCover ?? face.eye.lid.cover

  const parts: SvgPartShape[] = characterType.parts
    .map((part) => {
      const capLen = part.height ?? part.length
      const capExtraY = part.kind === 'capsule' && capLen ? capLen * 0.5 : 0
      const rx = Number((part.radius * part.scale[0] * sizeMul * SVG_UNIT).toFixed(2))
      const ry = Number(((part.radius + capExtraY) * part.scale[1] * sizeMul * SVG_UNIT).toFixed(2))
      const rz = part.rotation?.[2] ?? 0
      const rotateDeg = Math.abs(rz) > 0.01 ? Number((-rz).toFixed(2)) : undefined
      return {
        id: part.id,
        cx: toSvgX(part.position[0] * spread),
        cy: toSvgY(part.position[1] * spread),
        rx: Math.max(1, rx),
        ry: Math.max(1, ry),
        fill: resolvePartRoleColor(part.role, persona, characterType),
        opacity: Number(part.opacity.toFixed(3)),
        ...(rotateDeg !== undefined ? { rotateDeg } : {}),
        z: part.position[2],
      }
    })
    .sort((a, b) => a.z - b.z)

  const cheeks = (['cheekLeft', 'cheekRight'] as const).map((key) => {
    const pos = face.layout[key]
    return {
      cx: toSvgX(pos.x),
      cy: toSvgY(pos.y),
      rx: Number((face.cheek.scaleX * SVG_UNIT * 0.65).toFixed(2)),
      ry: Number((face.cheek.scaleY * SVG_UNIT * 0.65).toFixed(2)),
      fill: face.cheek.color,
      opacity: Number(Math.max(0, Math.min(1, face.cheek.opacity)).toFixed(3)),
    }
  })

  const eyes: SvgEyeShape[] = (['left', 'right'] as const).map((side) => {
    const e = resolveEye(face, side)
    const pos = face.layout[side]
    const cx = toSvgX(pos.x)
    const cy = toSvgY(pos.y)
    const rx = Number(Math.max(2, e.size * SVG_UNIT * 0.5).toFixed(2))
    const ry = Number(Math.max(1.5, rx * e.aspect * (1 - lidCover * 0.75)).toFixed(2))
    return {
      side,
      cx,
      cy,
      rx,
      ry,
      irisColor: e.iris.inner,
      pupilCx: toSvgX(pos.x + e.pupil.offsetX + gazeX),
      pupilCy: toSvgY(pos.y + e.pupil.offsetY + gazeY),
      pupilR: Number(Math.max(1.5, e.pupil.size * SVG_UNIT * 0.55).toFixed(2)),
      pupilColor: e.iris.outer,
      highlightCx: toSvgX(pos.x + e.highlight.x),
      highlightCy: toSvgY(pos.y + e.highlight.y),
      highlightR: Number(Math.max(1, e.highlight.size * SVG_UNIT * 0.55).toFixed(2)),
      highlightOpacity: Number(e.highlight.opacity.toFixed(3)),
      closed: lidCover >= 0.85,
      lidColor: e.lid.lineColor,
    }
  })

  return {
    viewBox: '0 0 200 200',
    title: persona.name,
    parts,
    cheeks,
    eyes,
    mouth: buildMouthPath(face, gazeX),
  }
}

function escapeXml(raw: string): string {
  return raw
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
}

export function renderCharacterSvgString(model: CharacterSvgModel): string {
  const partsXml = model.parts
    .map((p) => {
      const rotAttr =
        p.rotateDeg !== undefined ? ` transform="rotate(${p.rotateDeg} ${p.cx} ${p.cy})"` : ''
      return `<ellipse cx="${p.cx}" cy="${p.cy}" rx="${p.rx}" ry="${p.ry}" fill="${escapeXml(p.fill)}" opacity="${p.opacity}"${rotAttr} />`
    })
    .join('')

  const cheeksXml = model.cheeks
    .map(
      (c) =>
        `<ellipse cx="${c.cx}" cy="${c.cy}" rx="${c.rx}" ry="${c.ry}" fill="${escapeXml(c.fill)}" opacity="${c.opacity}" />`,
    )
    .join('')

  const eyesXml = model.eyes
    .map((e) => {
      if (e.closed) {
        const x1 = (e.cx - e.rx).toFixed(2)
        const x2 = (e.cx + e.rx).toFixed(2)
        const qy = (e.cy + e.rx * 0.4).toFixed(2)
        return `<path d="M ${x1} ${e.cy} Q ${e.cx} ${qy} ${x2} ${e.cy}" stroke="${escapeXml(e.lidColor)}" stroke-width="2.4" stroke-linecap="round" fill="none" />`
      }
      return [
        `<ellipse cx="${e.cx}" cy="${e.cy}" rx="${e.rx}" ry="${e.ry}" fill="${escapeXml(e.irisColor)}" />`,
        `<circle cx="${e.pupilCx}" cy="${e.pupilCy}" r="${e.pupilR}" fill="${escapeXml(e.pupilColor)}" />`,
        `<circle cx="${e.highlightCx}" cy="${e.highlightCy}" r="${e.highlightR}" fill="#ffffff" opacity="${e.highlightOpacity}" />`,
      ].join('')
    })
    .join('')

  const m = model.mouth
  const mouthXml = m.isDot
    ? `<circle cx="${m.cx}" cy="${m.cy}" r="${m.r}" fill="${escapeXml(m.fill)}" />`
    : `<path d="${m.d}" stroke="${escapeXml(m.stroke)}" stroke-width="${m.strokeWidth}" stroke-linecap="round" stroke-linejoin="round" fill="${escapeXml(m.fill)}" />`

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${model.viewBox}" role="img" aria-label="${escapeXml(model.title)}"><title>${escapeXml(model.title)}</title>${partsXml}${cheeksXml}${eyesXml}${mouthXml}</svg>`
}
