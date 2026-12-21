export type Vec3Tuple = readonly [number, number, number]

export type CharacterPartKind = 'puff' | 'sphere' | 'ellipsoid' | 'capsule'

export type CharacterPartRole = 'back' | 'back-light' | 'body' | 'face' | 'tail' | 'accent'

export type MouthStyle = 'smile' | 'cat' | 'line' | 'dot'

export type CharacterShaderKind = 'fluffy' | 'smooth'

export interface CharacterPalette {
  body: string
  face: string
  back: string
  cheek: string
  eyeIris: string
  eyePupil: string
  mouth: string
}

export interface CloudParams {
  size: number
  spread: number
  opacity: number
  softness: number
  motion: number
  speed: number
}

export interface CharacterPartSpec {
  id: string
  kind: CharacterPartKind
  role: CharacterPartRole
  radius: number
  position: Vec3Tuple
  scale: Vec3Tuple
  opacity: number
  length?: number
}

export interface Vec3Object {
  x: number
  y: number
  z: number
}

export interface CharacterFaceLayout {
  eyeLeft: Vec3Object
  eyeRight: Vec3Object
  eyeSize: number
  pupilSize: number
  highlightOpacity: number
  mouthStyle: MouthStyle
  mouthSize: number
  cheekOpacity: number
  mouthPosition?: Vec3Object
  cheekLeft?: Vec3Object
  cheekRight?: Vec3Object
}

export interface CharacterPresetSpec {
  id: string
  name: string
  palette?: Partial<CharacterPalette>
  mouthStyle?: MouthStyle
  temperament?: {
    kimochi?: number
    tension?: number
    natsuki?: number
  }
}

export interface CharacterType {
  schemaVersion: 1
  typeId: string
  name: string
  description: string
  shader: CharacterShaderKind
  scale: number
  defaultPalette: CharacterPalette
  cloud?: CloudParams
  parts: readonly CharacterPartSpec[]
  faceLayout: CharacterFaceLayout
  presets?: readonly CharacterPresetSpec[]
}

export type ValidationResult<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly errors: readonly string[] }

export const CHARACTER_TYPE_ID_PATTERN = /^[a-z0-9][a-z0-9-]{0,31}$/

const PALETTE_KEYS = ['body', 'face', 'back', 'cheek', 'eyeIris', 'eyePupil', 'mouth'] as const
const VALID_PART_KINDS = new Set<string>(['puff', 'sphere', 'ellipsoid', 'capsule'])
const VALID_PART_ROLES = new Set<string>(['back', 'back-light', 'body', 'face', 'tail', 'accent'])
const VALID_MOUTH_STYLES = new Set<string>(['smile', 'cat', 'line', 'dot'])
const VALID_SHADERS = new Set<string>(['fluffy', 'smooth'])
const HEX_COLOR_PATTERN = /^#[0-9a-fA-F]{6}$/

export const defaultCloudParams: CloudParams = {
  size: 1.35,
  spread: 1.4,
  opacity: 0.97,
  softness: 0.12,
  motion: 0.08,
  speed: 1.3,
}

export const CREO_CLOUD_TYPE: CharacterType = {
  schemaVersion: 1,
  typeId: 'creo-cloud',
  name: 'Creo Cloud',
  description: 'ふわふわした雲のキャラクター',
  shader: 'fluffy',
  scale: 4.8,
  defaultPalette: {
    body: '#f06292',
    face: '#ffd1dc',
    back: '#8469a9',
    cheek: '#ff99bb',
    eyeIris: '#a07828',
    eyePupil: '#2a1a08',
    mouth: '#2d2235',
  },
  cloud: defaultCloudParams,
  parts: [
    {
      id: 'back-main',
      kind: 'puff',
      role: 'back',
      radius: 0.7,
      position: [-0.15, 0.1, -0.3],
      scale: [1.0, 0.9, 0.8],
      opacity: 0.85,
    },
    {
      id: 'back-top',
      kind: 'puff',
      role: 'back-light',
      radius: 0.4,
      position: [-0.1, 0.65, -0.2],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.8,
    },
    {
      id: 'back-left',
      kind: 'puff',
      role: 'back-light',
      radius: 0.35,
      position: [-0.55, -0.1, -0.15],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.8,
    },
    {
      id: 'body',
      kind: 'puff',
      role: 'body',
      radius: 0.75,
      position: [0.1, 0.0, 0.0],
      scale: [1.0, 0.95, 0.9],
      opacity: 0.9,
    },
    {
      id: 'face-main',
      kind: 'puff',
      role: 'face',
      radius: 0.6,
      position: [0.15, -0.05, 0.35],
      scale: [1.1, 0.9, 0.8],
      opacity: 0.95,
    },
    {
      id: 'face-bump-tr',
      kind: 'puff',
      role: 'face',
      radius: 0.25,
      position: [0.45, 0.25, 0.4],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.95,
    },
    {
      id: 'face-bump-tl',
      kind: 'puff',
      role: 'face',
      radius: 0.22,
      position: [-0.2, 0.3, 0.35],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.95,
    },
    {
      id: 'face-bump-br',
      kind: 'puff',
      role: 'face',
      radius: 0.2,
      position: [0.5, -0.15, 0.45],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.95,
    },
    {
      id: 'face-bump-bl',
      kind: 'puff',
      role: 'face',
      radius: 0.22,
      position: [-0.15, -0.3, 0.4],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.95,
    },
    {
      id: 'tail-stem',
      kind: 'puff',
      role: 'tail',
      radius: 0.15,
      position: [-0.1, -0.7, -0.1],
      scale: [0.8, 1.5, 0.8],
      opacity: 0.7,
    },
    {
      id: 'tail-tip',
      kind: 'puff',
      role: 'tail',
      radius: 0.08,
      position: [-0.05, -1.0, -0.05],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.7,
    },
  ],
  faceLayout: {
    eyeLeft: { x: -0.12, y: 0.05, z: 0.85 },
    eyeRight: { x: 0.3, y: 0.05, z: 0.82 },
    eyeSize: 0.16,
    pupilSize: 0.05,
    highlightOpacity: 0.95,
    mouthStyle: 'smile',
    mouthSize: 0.32,
    cheekOpacity: 0.5,
    mouthPosition: { x: 0.09, y: -0.08, z: 0.85 },
    cheekLeft: { x: -0.22, y: -0.05, z: 0.82 },
    cheekRight: { x: 0.42, y: -0.05, z: 0.8 },
  },
  presets: [
    {
      id: 'default',
      name: 'Creo',
      palette: {
        body: '#f06292',
        face: '#ffd1dc',
        back: '#8469a9',
        cheek: '#ff99bb',
        eyeIris: '#a07828',
        eyePupil: '#2a1a08',
        mouth: '#2d2235',
      },
      mouthStyle: 'smile',
      temperament: { kimochi: 0.5, tension: 0.5, natsuki: 0.5 },
    },
    {
      id: 'sunset',
      name: 'Sunset Creo',
      palette: {
        body: '#e8762d',
        face: '#f5c842',
        back: '#c93545',
        cheek: '#f5c842',
        eyeIris: '#f5c842',
        eyePupil: '#5a3a10',
        mouth: '#8a1a3a',
      },
      mouthStyle: 'smile',
      temperament: { kimochi: 0.65, tension: 0.6, natsuki: 0.65 },
    },
    {
      id: 'midnight',
      name: 'Midnight Creo',
      palette: {
        body: '#4a3560',
        face: '#9d86c9',
        back: '#2d2235',
        cheek: '#6a4dba',
        eyeIris: '#2a6b7c',
        eyePupil: '#0a2030',
        mouth: '#9d86c9',
      },
      mouthStyle: 'line',
      temperament: { kimochi: 0.45, tension: 0.3, natsuki: 0.35 },
    },
    {
      id: 'sakura',
      name: 'Sakura Creo',
      palette: {
        body: '#f8b4c8',
        face: '#fde8ef',
        back: '#d4a0b0',
        cheek: '#f8b4c8',
        eyeIris: '#d4a853',
        eyePupil: '#6b4a20',
        mouth: '#c9707d',
      },
      mouthStyle: 'cat',
      temperament: { kimochi: 0.75, tension: 0.45, natsuki: 0.7 },
    },
  ],
}

export const BUILTIN_CHARACTER_CATALOG: readonly CharacterType[] = [CREO_CLOUD_TYPE]

function isRecord(x: unknown): x is Record<string, unknown> {
  return typeof x === 'object' && x !== null && !Array.isArray(x)
}

function isFiniteNumber(x: unknown): x is number {
  return typeof x === 'number' && Number.isFinite(x)
}

function isVec3Tuple(x: unknown): x is Vec3Tuple {
  return Array.isArray(x) && x.length === 3 && x.every(isFiniteNumber)
}

function isPositiveVec3Tuple(x: unknown): x is Vec3Tuple {
  return isVec3Tuple(x) && x.every((v) => v > 0)
}

function isVec3Object(x: unknown): x is Vec3Object {
  return isRecord(x) && isFiniteNumber(x.x) && isFiniteNumber(x.y) && isFiniteNumber(x.z)
}

export function isValidHexColor(x: unknown): x is string {
  return typeof x === 'string' && HEX_COLOR_PATTERN.test(x)
}

export function validateCharacterType(input: unknown): ValidationResult<CharacterType> {
  const errors: string[] = []
  if (!isRecord(input)) {
    return { ok: false, errors: ['CharacterType must be an object'] }
  }
  if (input.schemaVersion !== 1) {
    errors.push('schemaVersion must be 1')
  }
  if (typeof input.typeId !== 'string' || !CHARACTER_TYPE_ID_PATTERN.test(input.typeId)) {
    errors.push('typeId must match ^[a-z0-9][a-z0-9-]{0,31}$')
  }
  if (typeof input.name !== 'string' || input.name.trim().length === 0) {
    errors.push('name must be a non-empty string')
  }
  if (typeof input.description !== 'string') {
    errors.push('description must be a string')
  }
  if (typeof input.shader !== 'string' || !VALID_SHADERS.has(input.shader)) {
    errors.push('shader must be "fluffy" or "smooth"')
  }
  if (!isFiniteNumber(input.scale) || input.scale <= 0 || input.scale > 50) {
    errors.push('scale must be a positive finite number <= 50')
  }

  let cleanPalette: CharacterPalette | undefined
  const pal = input.defaultPalette
  if (!isRecord(pal)) {
    errors.push('defaultPalette must be an object')
  } else {
    for (const key of PALETTE_KEYS) {
      if (!isValidHexColor(pal[key])) {
        errors.push(`defaultPalette.${key} must be a #RRGGBB hex color`)
      }
    }
    if (errors.length === 0) {
      cleanPalette = {
        body: pal.body as string,
        face: pal.face as string,
        back: pal.back as string,
        cheek: pal.cheek as string,
        eyeIris: pal.eyeIris as string,
        eyePupil: pal.eyePupil as string,
        mouth: pal.mouth as string,
      }
    }
  }

  let cleanCloud: CloudParams | undefined
  if (input.cloud !== undefined) {
    const cl = input.cloud
    if (!isRecord(cl)) {
      errors.push('cloud must be an object when provided')
    } else {
      if (!isFiniteNumber(cl.size) || cl.size <= 0) errors.push('cloud.size must be > 0')
      if (!isFiniteNumber(cl.spread) || cl.spread <= 0) errors.push('cloud.spread must be > 0')
      if (!isFiniteNumber(cl.opacity) || cl.opacity < 0 || cl.opacity > 1) {
        errors.push('cloud.opacity must be in [0, 1]')
      }
      if (!isFiniteNumber(cl.softness) || cl.softness < 0 || cl.softness > 1) {
        errors.push('cloud.softness must be in [0, 1]')
      }
      if (!isFiniteNumber(cl.motion) || cl.motion < 0) errors.push('cloud.motion must be >= 0')
      if (!isFiniteNumber(cl.speed) || cl.speed < 0) errors.push('cloud.speed must be >= 0')
      if (errors.length === 0) {
        cleanCloud = {
          size: cl.size as number,
          spread: cl.spread as number,
          opacity: cl.opacity as number,
          softness: cl.softness as number,
          motion: cl.motion as number,
          speed: cl.speed as number,
        }
      }
    }
  }

  const cleanParts: CharacterPartSpec[] = []
  if (!Array.isArray(input.parts) || input.parts.length === 0) {
    errors.push('parts must be a non-empty array')
  } else {
    input.parts.forEach((part, idx) => {
      if (!isRecord(part)) {
        errors.push(`parts[${idx}] must be an object`)
        return
      }
      if (typeof part.id !== 'string' || part.id.length === 0) {
        errors.push(`parts[${idx}].id must be a non-empty string`)
      }
      if (typeof part.kind !== 'string' || !VALID_PART_KINDS.has(part.kind)) {
        errors.push(`parts[${idx}].kind is invalid`)
      }
      if (typeof part.role !== 'string' || !VALID_PART_ROLES.has(part.role)) {
        errors.push(`parts[${idx}].role is invalid`)
      }
      if (!isFiniteNumber(part.radius) || part.radius <= 0) {
        errors.push(`parts[${idx}].radius must be > 0`)
      }
      if (!isVec3Tuple(part.position)) {
        errors.push(`parts[${idx}].position must be [x, y, z]`)
      }
      if (!isPositiveVec3Tuple(part.scale)) {
        errors.push(`parts[${idx}].scale must be positive [sx, sy, sz]`)
      }
      if (!isFiniteNumber(part.opacity) || part.opacity < 0 || part.opacity > 1) {
        errors.push(`parts[${idx}].opacity must be in [0, 1]`)
      }
      if (part.length !== undefined && (!isFiniteNumber(part.length) || part.length <= 0)) {
        errors.push(`parts[${idx}].length must be > 0 when provided`)
      }
      if (errors.length === 0) {
        const pos = part.position as Vec3Tuple
        const scl = part.scale as Vec3Tuple
        cleanParts.push({
          id: part.id as string,
          kind: part.kind as CharacterPartKind,
          role: part.role as CharacterPartRole,
          radius: part.radius as number,
          position: [pos[0], pos[1], pos[2]],
          scale: [scl[0], scl[1], scl[2]],
          opacity: part.opacity as number,
          ...(part.length !== undefined ? { length: part.length as number } : {}),
        })
      }
    })
  }

  let cleanFaceLayout: CharacterFaceLayout | undefined
  const fl = input.faceLayout
  if (!isRecord(fl)) {
    errors.push('faceLayout must be an object')
  } else {
    if (!isVec3Object(fl.eyeLeft)) errors.push('faceLayout.eyeLeft must be {x, y, z}')
    if (!isVec3Object(fl.eyeRight)) errors.push('faceLayout.eyeRight must be {x, y, z}')
    if (!isFiniteNumber(fl.eyeSize) || fl.eyeSize <= 0) errors.push('faceLayout.eyeSize > 0')
    if (!isFiniteNumber(fl.pupilSize) || fl.pupilSize <= 0) errors.push('faceLayout.pupilSize > 0')
    if (
      !isFiniteNumber(fl.highlightOpacity) ||
      fl.highlightOpacity < 0 ||
      fl.highlightOpacity > 1
    ) {
      errors.push('faceLayout.highlightOpacity must be in [0, 1]')
    }
    if (typeof fl.mouthStyle !== 'string' || !VALID_MOUTH_STYLES.has(fl.mouthStyle)) {
      errors.push('faceLayout.mouthStyle must be smile | cat | line | dot')
    }
    if (!isFiniteNumber(fl.mouthSize) || fl.mouthSize <= 0) errors.push('faceLayout.mouthSize > 0')
    if (!isFiniteNumber(fl.cheekOpacity) || fl.cheekOpacity < 0 || fl.cheekOpacity > 1) {
      errors.push('faceLayout.cheekOpacity must be in [0, 1]')
    }
    for (const optVec of ['mouthPosition', 'cheekLeft', 'cheekRight'] as const) {
      if (fl[optVec] !== undefined && !isVec3Object(fl[optVec])) {
        errors.push(`faceLayout.${optVec} must be {x, y, z} when provided`)
      }
    }
    if (errors.length === 0) {
      const copyVec = (v: Vec3Object): Vec3Object => ({ x: v.x, y: v.y, z: v.z })
      cleanFaceLayout = {
        eyeLeft: copyVec(fl.eyeLeft as Vec3Object),
        eyeRight: copyVec(fl.eyeRight as Vec3Object),
        eyeSize: fl.eyeSize as number,
        pupilSize: fl.pupilSize as number,
        highlightOpacity: fl.highlightOpacity as number,
        mouthStyle: fl.mouthStyle as MouthStyle,
        mouthSize: fl.mouthSize as number,
        cheekOpacity: fl.cheekOpacity as number,
        ...(fl.mouthPosition ? { mouthPosition: copyVec(fl.mouthPosition as Vec3Object) } : {}),
        ...(fl.cheekLeft ? { cheekLeft: copyVec(fl.cheekLeft as Vec3Object) } : {}),
        ...(fl.cheekRight ? { cheekRight: copyVec(fl.cheekRight as Vec3Object) } : {}),
      }
    }
  }

  let cleanPresets: CharacterPresetSpec[] | undefined
  if (input.presets !== undefined) {
    if (!Array.isArray(input.presets)) {
      errors.push('presets must be an array when provided')
    } else {
      cleanPresets = []
      input.presets.forEach((pr, idx) => {
        if (!isRecord(pr)) {
          errors.push(`presets[${idx}] must be an object`)
          return
        }
        if (typeof pr.id !== 'string' || pr.id.trim().length === 0) {
          errors.push(`presets[${idx}].id must be a non-empty string`)
        }
        if (typeof pr.name !== 'string' || pr.name.trim().length === 0) {
          errors.push(`presets[${idx}].name must be a non-empty string`)
        }
        let presetPalette: Partial<CharacterPalette> | undefined
        if (pr.palette !== undefined) {
          if (!isRecord(pr.palette)) {
            errors.push(`presets[${idx}].palette must be an object`)
          } else {
            presetPalette = {}
            for (const k of Object.keys(pr.palette)) {
              if (!(PALETTE_KEYS as readonly string[]).includes(k)) {
                errors.push(`presets[${idx}].palette.${k} is unknown`)
              } else if (!isValidHexColor(pr.palette[k])) {
                errors.push(`presets[${idx}].palette.${k} must be #RRGGBB`)
              } else {
                presetPalette[k as keyof CharacterPalette] = pr.palette[k] as string
              }
            }
          }
        }
        if (
          pr.mouthStyle !== undefined &&
          (typeof pr.mouthStyle !== 'string' || !VALID_MOUTH_STYLES.has(pr.mouthStyle))
        ) {
          errors.push(`presets[${idx}].mouthStyle is invalid`)
        }
        let presetTemp: CharacterPresetSpec['temperament']
        if (pr.temperament !== undefined) {
          if (!isRecord(pr.temperament)) {
            errors.push(`presets[${idx}].temperament must be an object`)
          } else {
            presetTemp = {}
            for (const axis of ['kimochi', 'tension', 'natsuki'] as const) {
              const val = pr.temperament[axis]
              if (val !== undefined) {
                if (!isFiniteNumber(val) || val < 0 || val > 1) {
                  errors.push(`presets[${idx}].temperament.${axis} must be in [0, 1]`)
                } else {
                  presetTemp[axis] = val
                }
              }
            }
          }
        }
        if (errors.length === 0) {
          cleanPresets?.push({
            id: (pr.id as string).trim(),
            name: (pr.name as string).trim(),
            ...(presetPalette ? { palette: presetPalette } : {}),
            ...(pr.mouthStyle !== undefined ? { mouthStyle: pr.mouthStyle as MouthStyle } : {}),
            ...(presetTemp ? { temperament: presetTemp } : {}),
          })
        }
      })
    }
  }

  if (errors.length > 0 || !cleanPalette || !cleanFaceLayout) {
    return { ok: false, errors }
  }
  return {
    ok: true,
    value: {
      schemaVersion: 1,
      typeId: input.typeId as string,
      name: (input.name as string).trim(),
      description: input.description as string,
      shader: input.shader as CharacterShaderKind,
      scale: input.scale as number,
      defaultPalette: cleanPalette,
      ...(cleanCloud ? { cloud: cleanCloud } : {}),
      parts: cleanParts,
      faceLayout: cleanFaceLayout,
      ...(cleanPresets ? { presets: cleanPresets } : {}),
    },
  }
}

export function parseCharacterCatalogJson(raw: string): ValidationResult<CharacterType[]> {
  let parsed: unknown
  try {
    parsed = JSON.parse(raw)
  } catch (err) {
    return {
      ok: false,
      errors: [`Invalid JSON: ${err instanceof Error ? err.message : String(err)}`],
    }
  }
  const list = Array.isArray(parsed)
    ? parsed
    : isRecord(parsed) && Array.isArray(parsed.types)
      ? parsed.types
      : null
  if (!list) {
    return {
      ok: false,
      errors: ['Catalog JSON must be an array of CharacterType or { types: [...] }'],
    }
  }
  const out: CharacterType[] = []
  const errors: string[] = []
  list.forEach((entry, idx) => {
    const res = validateCharacterType(entry)
    if (res.ok) {
      out.push(res.value)
    } else {
      for (const e of res.errors) errors.push(`[${idx}] ${e}`)
    }
  })
  return errors.length > 0 ? { ok: false, errors } : { ok: true, value: out }
}

export function mergeCharacterCatalog(
  externalTypes?: readonly CharacterType[],
  baseCatalog: readonly CharacterType[] = BUILTIN_CHARACTER_CATALOG,
): CharacterType[] {
  const byId = new Map<string, CharacterType>()
  for (const t of baseCatalog) {
    byId.set(t.typeId, t)
  }
  if (externalTypes) {
    for (const t of externalTypes) {
      const checked = validateCharacterType(t)
      if (checked.ok) {
        byId.set(checked.value.typeId, checked.value)
      }
    }
  }
  return [...byId.values()]
}

export function findCharacterType(
  typeId: string | undefined,
  catalog: readonly CharacterType[] = BUILTIN_CHARACTER_CATALOG,
): CharacterType {
  if (typeId) {
    const found = catalog.find((t) => t.typeId === typeId)
    if (found) return found
  }
  return catalog[0] ?? CREO_CLOUD_TYPE
}
