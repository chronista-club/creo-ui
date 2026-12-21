import {
  BUILTIN_CHARACTER_CATALOG,
  CHARACTER_TYPE_ID_PATTERN,
  type CharacterType,
  CREO_CLOUD_TYPE,
  findCharacterType,
  isValidHexColor,
  type MouthStyle,
  type ValidationResult,
} from './catalog'

export interface CUStyle {
  name: string
  cloud: {
    body: string
    face: string
    back: string
  }
  eye: {
    iris: string
    pupil: string
    size: number
    pupilSize: number
    highlightOpacity: number
  }
  mouth: {
    style: MouthStyle
    color: string
    size: number
  }
  cheek: {
    color: string
    opacity: number
  }
  scale: number
}

export const defaultCreoStyle: CUStyle = {
  name: 'Creo',
  cloud: {
    body: '#f06292',
    face: '#ffd1dc',
    back: '#8469a9',
  },
  eye: {
    iris: '#a07828',
    pupil: '#2a1a08',
    size: 0.16,
    pupilSize: 0.05,
    highlightOpacity: 0.95,
  },
  mouth: {
    style: 'smile',
    color: '#2d2235',
    size: 0.32,
  },
  cheek: {
    color: '#ff99bb',
    opacity: 0.5,
  },
  scale: 4.8,
}

export const creoPresets: Record<string, CUStyle> = {
  default: defaultCreoStyle,
  sunset: {
    name: 'Sunset Creo',
    cloud: { body: '#e8762d', face: '#f5c842', back: '#c93545' },
    eye: {
      iris: '#f5c842',
      pupil: '#5a3a10',
      size: 0.16,
      pupilSize: 0.05,
      highlightOpacity: 0.9,
    },
    mouth: { style: 'smile', color: '#8a1a3a', size: 0.32 },
    cheek: { color: '#f5c842', opacity: 0.4 },
    scale: 4.8,
  },
  midnight: {
    name: 'Midnight Creo',
    cloud: { body: '#4a3560', face: '#9d86c9', back: '#2d2235' },
    eye: {
      iris: '#2a6b7c',
      pupil: '#0a2030',
      size: 0.18,
      pupilSize: 0.04,
      highlightOpacity: 1.0,
    },
    mouth: { style: 'line', color: '#9d86c9', size: 0.28 },
    cheek: { color: '#6a4dba', opacity: 0.3 },
    scale: 4.8,
  },
  sakura: {
    name: 'Sakura Creo',
    cloud: { body: '#f8b4c8', face: '#fde8ef', back: '#d4a0b0' },
    eye: {
      iris: '#d4a853',
      pupil: '#6b4a20',
      size: 0.15,
      pupilSize: 0.05,
      highlightOpacity: 0.95,
    },
    mouth: { style: 'cat', color: '#c9707d', size: 0.3 },
    cheek: { color: '#f8b4c8', opacity: 0.6 },
    scale: 4.8,
  },
}

export interface CreoTemperament {
  kimochi: number
  tension: number
  natsuki: number
}

export const neutralTemperament: CreoTemperament = {
  kimochi: 0.5,
  tension: 0.5,
  natsuki: 0.5,
}

export interface CreoMotion {
  breath: { daySpeed: number; nightSpeed: number; amp: number }
  sway: { daySpeed: number; nightSpeed: number; ampZ: number; ampX: number }
  tail: { speed: number; amp: number; tipAmp: number; tipShift: number }
  blink: { intervalMin: number; intervalMax: number; durationMs: number }
  gaze: { ampX: number; speedX: number; ampY: number; speedY: number }
  cheek: { brightness: number; amp: number; speed: number }
  noise: { day: number; night: number }
  intro: {
    riseDuration: number
    faceRevealDuration: number
    fadeFraction: number
    opacity: number
    transmittance: number
    transmittanceBoost: number
  }
  night: { after: number; before: number }
}

export const baseMotion: CreoMotion = {
  breath: { daySpeed: 0.5, nightSpeed: 0.3, amp: 0.4 },
  sway: { daySpeed: 0.25, nightSpeed: 0.15, ampZ: 0.04, ampX: 0.02 },
  tail: { speed: 0.8, amp: 0.15, tipAmp: 0.2, tipShift: 0.05 },
  blink: { intervalMin: 12.5, intervalMax: 30.0, durationMs: 120 },
  gaze: { ampX: 0.01, speedX: 0.4, ampY: 0.005, speedY: 0.3 },
  cheek: { brightness: 1, amp: 0.2, speed: 1.2 },
  noise: { day: 0.12, night: 0.06 },
  intro: {
    riseDuration: 1.8,
    faceRevealDuration: 0.35,
    fadeFraction: 0.8,
    opacity: 0.9,
    transmittance: 0.35,
    transmittanceBoost: 0.5,
  },
  night: { after: 0.85, before: 0.2 },
}

export function deriveMotion(t: CreoTemperament, base: CreoMotion = baseMotion): CreoMotion {
  const tempo = 0.5 + t.tension
  const amp = 0.5 + t.tension
  const warmth = 0.5 + t.kimochi
  const gazeReach = 0.5 + t.natsuki
  return {
    breath: {
      daySpeed: base.breath.daySpeed * tempo,
      nightSpeed: base.breath.nightSpeed * tempo,
      amp: base.breath.amp * amp,
    },
    sway: {
      daySpeed: base.sway.daySpeed * tempo,
      nightSpeed: base.sway.nightSpeed * tempo,
      ampZ: base.sway.ampZ * amp,
      ampX: base.sway.ampX * amp,
    },
    tail: {
      speed: base.tail.speed * tempo,
      amp: base.tail.amp * amp,
      tipAmp: base.tail.tipAmp * amp,
      tipShift: base.tail.tipShift * amp,
    },
    blink: {
      intervalMin: base.blink.intervalMin / tempo,
      intervalMax: base.blink.intervalMax / tempo,
      durationMs: base.blink.durationMs,
    },
    gaze: {
      ampX: base.gaze.ampX * gazeReach,
      speedX: base.gaze.speedX * tempo,
      ampY: base.gaze.ampY * gazeReach,
      speedY: base.gaze.speedY * tempo,
    },
    cheek: {
      brightness: base.cheek.brightness * warmth,
      amp: base.cheek.amp,
      speed: base.cheek.speed * tempo,
    },
    noise: {
      day: base.noise.day * amp,
      night: base.noise.night * amp,
    },
    intro: { ...base.intro },
    night: { ...base.night },
  }
}

export type CreoMotionOverride = {
  [K in keyof CreoMotion]?: Partial<CreoMotion[K]>
}

export const MAX_PERSONA_BYTES = 16 * 1024
export const MAX_PERSONA_SEED = 0xffffffff

export interface CreoPersona {
  schemaVersion: 1
  typeId: string
  name: string
  style: CUStyle
  temperament: CreoTemperament
  motion?: CreoMotionOverride
  seed: number
}

export const defaultPersona: CreoPersona = {
  schemaVersion: 1,
  typeId: CREO_CLOUD_TYPE.typeId,
  name: 'Creo',
  style: defaultCreoStyle,
  temperament: neutralTemperament,
  seed: 1,
}

export function clamp01(v: number): number {
  if (!Number.isFinite(v)) return 0.5
  return Math.max(0, Math.min(1, v))
}

export function personaFromStyle(
  style: CUStyle,
  seed = 1,
  typeId = CREO_CLOUD_TYPE.typeId,
): CreoPersona {
  return {
    schemaVersion: 1,
    typeId,
    name: style.name || 'Creo',
    style,
    temperament: { ...neutralTemperament },
    seed: normalizeSeed(seed),
  }
}

function normalizeSeed(seed: unknown): number {
  if (typeof seed !== 'number' || !Number.isFinite(seed)) return 1
  const n = Math.trunc(seed)
  if (n < 0) return 0
  if (n > MAX_PERSONA_SEED) return MAX_PERSONA_SEED
  return n >>> 0
}

function isRecord(x: unknown): x is Record<string, unknown> {
  return typeof x === 'object' && x !== null && !Array.isArray(x)
}

export function isPersona(x: unknown): x is CreoPersona {
  return isRecord(x) && 'style' in x && 'temperament' in x && 'seed' in x
}

export function styleFromCharacterType(type: CharacterType, presetId?: string): CUStyle {
  const preset = presetId ? type.presets?.find((p) => p.id === presetId) : undefined
  const pal = {
    ...type.defaultPalette,
    ...(preset?.palette ?? {}),
  }
  const fl = type.faceLayout
  return {
    name: preset?.name ?? type.name,
    cloud: {
      body: pal.body,
      face: pal.face,
      back: pal.back,
    },
    eye: {
      iris: pal.eyeIris,
      pupil: pal.eyePupil,
      size: fl.eyeSize,
      pupilSize: fl.pupilSize,
      highlightOpacity: fl.highlightOpacity,
    },
    mouth: {
      style: preset?.mouthStyle ?? fl.mouthStyle,
      color: pal.mouth,
      size: fl.mouthSize,
    },
    cheek: {
      color: pal.cheek,
      opacity: fl.cheekOpacity,
    },
    scale: type.scale,
  }
}

export function applyCharacterTypeToPersona(
  persona: CreoPersona,
  type: CharacterType,
  presetId?: string,
): CreoPersona {
  const preset = presetId ? type.presets?.find((p) => p.id === presetId) : undefined
  const nextStyle = styleFromCharacterType(type, presetId)
  const nextTemp: CreoTemperament = {
    kimochi: clamp01(preset?.temperament?.kimochi ?? persona.temperament.kimochi),
    tension: clamp01(preset?.temperament?.tension ?? persona.temperament.tension),
    natsuki: clamp01(preset?.temperament?.natsuki ?? persona.temperament.natsuki),
  }
  return {
    ...persona,
    schemaVersion: 1,
    typeId: type.typeId,
    name: preset?.name ?? persona.name,
    style: nextStyle,
    temperament: nextTemp,
  }
}

export function normalizePersona(
  input: unknown,
  catalog: readonly CharacterType[] = BUILTIN_CHARACTER_CATALOG,
): CreoPersona {
  if (!isRecord(input)) {
    return structuredClone(defaultPersona)
  }
  // Legacy CUStyle direct input
  if ('cloud' in input && 'eye' in input && 'mouth' in input && !('style' in input)) {
    const rawStyle = input as unknown as Partial<CUStyle>
    const style = normalizeStyle(rawStyle, defaultCreoStyle)
    return personaFromStyle(style, 1, CREO_CLOUD_TYPE.typeId)
  }

  const rawTypeId =
    typeof input.typeId === 'string' && CHARACTER_TYPE_ID_PATTERN.test(input.typeId)
      ? input.typeId
      : CREO_CLOUD_TYPE.typeId
  const charType = findCharacterType(rawTypeId, catalog)
  const fallbackStyle = styleFromCharacterType(charType)
  const style = normalizeStyle(
    isRecord(input.style) ? (input.style as Partial<CUStyle>) : undefined,
    fallbackStyle,
  )
  const rawTemp = isRecord(input.temperament) ? input.temperament : {}
  const temperament: CreoTemperament = {
    kimochi: clamp01(typeof rawTemp.kimochi === 'number' ? rawTemp.kimochi : 0.5),
    tension: clamp01(typeof rawTemp.tension === 'number' ? rawTemp.tension : 0.5),
    natsuki: clamp01(typeof rawTemp.natsuki === 'number' ? rawTemp.natsuki : 0.5),
  }
  const name =
    typeof input.name === 'string' && input.name.trim().length > 0
      ? input.name.trim().slice(0, 64)
      : style.name || charType.name

  const motion = isRecord(input.motion) ? (input.motion as CreoMotionOverride) : undefined

  return {
    schemaVersion: 1,
    typeId: rawTypeId,
    name,
    style,
    temperament,
    ...(motion ? { motion } : {}),
    seed: normalizeSeed(input.seed),
  }
}

function normalizeStyle(raw: Partial<CUStyle> | undefined, fallback: CUStyle): CUStyle {
  if (!raw) return structuredClone(fallback)
  const validMouth = new Set<string>(['smile', 'cat', 'line', 'dot'])
  const mouthStyle: MouthStyle =
    raw.mouth && typeof raw.mouth.style === 'string' && validMouth.has(raw.mouth.style)
      ? raw.mouth.style
      : fallback.mouth.style
  return {
    name: typeof raw.name === 'string' && raw.name.trim() ? raw.name.trim() : fallback.name,
    cloud: {
      body: isValidHexColor(raw.cloud?.body) ? raw.cloud.body : fallback.cloud.body,
      face: isValidHexColor(raw.cloud?.face) ? raw.cloud.face : fallback.cloud.face,
      back: isValidHexColor(raw.cloud?.back) ? raw.cloud.back : fallback.cloud.back,
    },
    eye: {
      iris: isValidHexColor(raw.eye?.iris) ? raw.eye.iris : fallback.eye.iris,
      pupil: isValidHexColor(raw.eye?.pupil) ? raw.eye.pupil : fallback.eye.pupil,
      size:
        typeof raw.eye?.size === 'number' && Number.isFinite(raw.eye.size) && raw.eye.size > 0
          ? raw.eye.size
          : fallback.eye.size,
      pupilSize:
        typeof raw.eye?.pupilSize === 'number' &&
        Number.isFinite(raw.eye.pupilSize) &&
        raw.eye.pupilSize > 0
          ? raw.eye.pupilSize
          : fallback.eye.pupilSize,
      highlightOpacity:
        typeof raw.eye?.highlightOpacity === 'number'
          ? clamp01(raw.eye.highlightOpacity)
          : fallback.eye.highlightOpacity,
    },
    mouth: {
      style: mouthStyle,
      color: isValidHexColor(raw.mouth?.color) ? raw.mouth.color : fallback.mouth.color,
      size:
        typeof raw.mouth?.size === 'number' && Number.isFinite(raw.mouth.size) && raw.mouth.size > 0
          ? raw.mouth.size
          : fallback.mouth.size,
    },
    cheek: {
      color: isValidHexColor(raw.cheek?.color) ? raw.cheek.color : fallback.cheek.color,
      opacity:
        typeof raw.cheek?.opacity === 'number'
          ? clamp01(raw.cheek.opacity)
          : fallback.cheek.opacity,
    },
    scale:
      typeof raw.scale === 'number' && Number.isFinite(raw.scale) && raw.scale > 0
        ? raw.scale
        : fallback.scale,
  }
}

export function validatePersona(input: unknown): ValidationResult<CreoPersona> {
  const errors: string[] = []
  if (!isRecord(input)) {
    return { ok: false, errors: ['CreoPersona must be an object'] }
  }
  const serialized = JSON.stringify(input)
  const byteLen = new TextEncoder().encode(serialized).byteLength
  if (byteLen > MAX_PERSONA_BYTES) {
    errors.push(`CreoPersona exceeds 16 KiB limit (${byteLen} bytes)`)
  }
  if (input.schemaVersion !== undefined && input.schemaVersion !== 1) {
    errors.push('schemaVersion must be 1')
  }
  if (
    input.typeId !== undefined &&
    (typeof input.typeId !== 'string' || !CHARACTER_TYPE_ID_PATTERN.test(input.typeId))
  ) {
    errors.push('typeId must match ^[a-z0-9][a-z0-9-]{0,31}$')
  }
  if (typeof input.name !== 'string' || input.name.trim().length === 0) {
    errors.push('name must be a non-empty string')
  }
  if (!isRecord(input.temperament)) {
    errors.push('temperament must be an object')
  } else {
    for (const axis of ['kimochi', 'tension', 'natsuki'] as const) {
      const val = input.temperament[axis]
      if (typeof val !== 'number' || !Number.isFinite(val) || val < 0 || val > 1) {
        errors.push(`temperament.${axis} must be a finite number in [0, 1]`)
      }
    }
  }
  if (
    typeof input.seed !== 'number' ||
    !Number.isInteger(input.seed) ||
    input.seed < 0 ||
    input.seed > MAX_PERSONA_SEED
  ) {
    errors.push(`seed must be an integer in 0..=${MAX_PERSONA_SEED}`)
  }
  if (!isRecord(input.style)) {
    errors.push('style must be an object')
  } else {
    const s = input.style
    if (!isRecord(s.cloud)) {
      errors.push('style.cloud must be an object')
    } else {
      for (const k of ['body', 'face', 'back'] as const) {
        if (!isValidHexColor(s.cloud[k])) errors.push(`style.cloud.${k} must be #RRGGBB`)
      }
    }
    if (!isRecord(s.eye)) {
      errors.push('style.eye must be an object')
    } else {
      if (!isValidHexColor(s.eye.iris)) errors.push('style.eye.iris must be #RRGGBB')
      if (!isValidHexColor(s.eye.pupil)) errors.push('style.eye.pupil must be #RRGGBB')
    }
    if (!isRecord(s.mouth)) {
      errors.push('style.mouth must be an object')
    } else {
      if (!isValidHexColor(s.mouth.color)) errors.push('style.mouth.color must be #RRGGBB')
      if (
        typeof s.mouth.style !== 'string' ||
        !['smile', 'cat', 'line', 'dot'].includes(s.mouth.style)
      ) {
        errors.push('style.mouth.style must be smile | cat | line | dot')
      }
    }
    if (!isRecord(s.cheek) || !isValidHexColor(s.cheek.color)) {
      errors.push('style.cheek.color must be #RRGGBB')
    }
  }

  if (errors.length > 0) {
    return { ok: false, errors }
  }
  return { ok: true, value: normalizePersona(input) }
}

export function resolveMotion(persona: CreoPersona): CreoMotion {
  const derived = deriveMotion(persona.temperament)
  const override = persona.motion
  if (!override) return derived
  const merge = <K extends keyof CreoMotion>(key: K): CreoMotion[K] => ({
    ...derived[key],
    ...(override[key] ?? {}),
  })
  return {
    breath: merge('breath'),
    sway: merge('sway'),
    tail: merge('tail'),
    blink: merge('blink'),
    gaze: merge('gaze'),
    cheek: merge('cheek'),
    noise: merge('noise'),
    intro: merge('intro'),
    night: merge('night'),
  }
}

export function createRng(seed: number): () => number {
  let a = seed >>> 0
  return () => {
    a = (a + 0x6d2b79f5) >>> 0
    let t = a
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

export function getTimeOfDay(now: Date = new Date()): number {
  return (now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds()) / 86400
}

const BASE64_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_'

export function encodePersonaParam(persona: CreoPersona): string {
  const bytes = new TextEncoder().encode(JSON.stringify(persona))
  let out = ''
  for (let i = 0; i < bytes.length; i += 3) {
    const b0 = bytes[i] ?? 0
    const has1 = i + 1 < bytes.length
    const has2 = i + 2 < bytes.length
    const b1 = has1 ? (bytes[i + 1] ?? 0) : 0
    const b2 = has2 ? (bytes[i + 2] ?? 0) : 0
    const triplet = (b0 << 16) | (b1 << 8) | b2
    out += BASE64_ALPHABET[(triplet >> 18) & 0x3f]
    out += BASE64_ALPHABET[(triplet >> 12) & 0x3f]
    if (has1) out += BASE64_ALPHABET[(triplet >> 6) & 0x3f]
    if (has2) out += BASE64_ALPHABET[triplet & 0x3f]
  }
  return out
}

export function decodePersonaParam(
  raw: string,
  catalog: readonly CharacterType[] = BUILTIN_CHARACTER_CATALOG,
): CreoPersona | null {
  const trimmed = raw.trim()
  if (!trimmed || trimmed.length > MAX_PERSONA_BYTES * 2) return null
  if (!/^[A-Za-z0-9_-]+$/.test(trimmed)) return null

  const cleanLen = trimmed.length
  if (cleanLen % 4 === 1) return null
  const outLen = Math.floor((cleanLen * 3) / 4)
  if (outLen > MAX_PERSONA_BYTES) return null

  const bytes = new Uint8Array(outLen)
  let outIdx = 0
  for (let i = 0; i < cleanLen; i += 4) {
    const c0 = BASE64_ALPHABET.indexOf(trimmed[i] ?? '')
    const c1 = BASE64_ALPHABET.indexOf(trimmed[i + 1] ?? '')
    const c2 = i + 2 < cleanLen ? BASE64_ALPHABET.indexOf(trimmed[i + 2] ?? '') : 0
    const c3 = i + 3 < cleanLen ? BASE64_ALPHABET.indexOf(trimmed[i + 3] ?? '') : 0
    if (c0 < 0 || c1 < 0 || c2 < 0 || c3 < 0) return null
    const triplet = (c0 << 18) | (c1 << 12) | (c2 << 6) | c3
    if (outIdx < outLen) bytes[outIdx++] = (triplet >> 16) & 0xff
    if (outIdx < outLen) bytes[outIdx++] = (triplet >> 8) & 0xff
    if (outIdx < outLen) bytes[outIdx++] = triplet & 0xff
  }

  try {
    const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes)
    const parsed: unknown = JSON.parse(text)
    if (!isRecord(parsed)) return null
    const norm = normalizePersona(parsed, catalog)
    return validatePersona(norm).ok ? norm : null
  } catch {
    return null
  }
}
