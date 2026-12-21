export type Vec3Tuple = readonly [number, number, number]

export type CharacterPartKind = 'puff' | 'sphere' | 'ellipsoid' | 'capsule'

export type CharacterPartRole = 'back' | 'back-light' | 'body' | 'face' | 'tail' | 'accent'

export type MouthStyle = 'smile' | 'cat' | 'line' | 'dot'

export type CharacterShaderKind = 'fluffy' | 'smooth' | 'matte' | 'glossy' | 'toon'

export interface CharacterPalette {
  body: string
  face: string
  back: string
  cheek: string
  eyeIris: string
  eyePupil: string
  mouth: string
  accent?: string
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
  /** Capsule cylinder height (`modeling-factory` v1 field) */
  height?: number
  /** Alias for `height` on capsule parts */
  length?: number
  /** Optional Euler rotation in degrees `[rx, ry, rz]` */
  rotation?: Vec3Tuple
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
  faceLayout?: Partial<CharacterFaceLayout>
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

const PALETTE_REQUIRED_KEYS = [
  'body',
  'face',
  'back',
  'cheek',
  'eyeIris',
  'eyePupil',
  'mouth',
] as const
const PALETTE_ALL_KEYS = [...PALETTE_REQUIRED_KEYS, 'accent'] as const
const VALID_PART_KINDS = new Set<string>(['puff', 'sphere', 'ellipsoid', 'capsule'])
const VALID_PART_ROLES = new Set<string>(['back', 'back-light', 'body', 'face', 'tail', 'accent'])
const VALID_MOUTH_STYLES = new Set<string>(['smile', 'cat', 'line', 'dot'])
const VALID_SHADERS = new Set<string>(['fluffy', 'smooth', 'matte', 'glossy', 'toon'])
const FACE_LAYOUT_KEYS = new Set<string>([
  'eyeLeft',
  'eyeRight',
  'eyeSize',
  'pupilSize',
  'highlightOpacity',
  'mouthStyle',
  'mouthSize',
  'cheekOpacity',
  'mouthPosition',
  'cheekLeft',
  'cheekRight',
])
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
  description: 'ふわふわした雲のキャラクター（オリジナル Creo 基準タイプ）',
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
      id: 'face',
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
      id: 'tail',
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
      faceLayout: { highlightOpacity: 0.9, cheekOpacity: 0.4 },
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
      faceLayout: {
        eyeSize: 0.18,
        pupilSize: 0.04,
        highlightOpacity: 1.0,
        mouthStyle: 'line',
        mouthSize: 0.28,
        cheekOpacity: 0.3,
      },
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
      faceLayout: {
        eyeSize: 0.15,
        mouthStyle: 'cat',
        mouthSize: 0.3,
        cheekOpacity: 0.6,
      },
      temperament: { kimochi: 0.75, tension: 0.45, natsuki: 0.7 },
    },
  ],
}

export const CREO_CAT_TYPE: CharacterType = {
  schemaVersion: 1,
  typeId: 'creo-cat',
  name: 'Creo Cat',
  description: 'ふわふわの耳としっぽを持つ猫フォルムキャラクター',
  shader: 'fluffy',
  scale: 4.6,
  defaultPalette: {
    body: '#f5d0a9',
    face: '#fff3e0',
    back: '#c68b59',
    cheek: '#ffab91',
    eyeIris: '#2e7d32',
    eyePupil: '#102010',
    mouth: '#4e342e',
    accent: '#ffb6c1',
  },
  cloud: {
    size: 1.25,
    spread: 1.2,
    opacity: 0.96,
    softness: 0.14,
    motion: 0.06,
    speed: 1.2,
  },
  parts: [
    {
      id: 'back-fluff',
      kind: 'puff',
      role: 'back',
      radius: 0.68,
      position: [0.0, 0.05, -0.28],
      scale: [1.05, 0.95, 0.8],
      opacity: 0.88,
    },
    {
      id: 'ear-left',
      kind: 'capsule',
      role: 'back',
      radius: 0.17,
      height: 0.38,
      position: [-0.46, 0.62, 0.05],
      scale: [1.0, 1.0, 0.72],
      rotation: [0.0, 0.0, 24.0],
      opacity: 0.95,
    },
    {
      id: 'ear-right',
      kind: 'capsule',
      role: 'back',
      radius: 0.17,
      height: 0.38,
      position: [0.46, 0.62, 0.05],
      scale: [1.0, 1.0, 0.72],
      rotation: [0.0, 0.0, -24.0],
      opacity: 0.95,
    },
    {
      id: 'ear-inner-left',
      kind: 'ellipsoid',
      role: 'accent',
      radius: 0.1,
      position: [-0.44, 0.6, 0.14],
      scale: [0.85, 1.35, 0.45],
      rotation: [0.0, 0.0, 24.0],
      opacity: 0.95,
    },
    {
      id: 'ear-inner-right',
      kind: 'ellipsoid',
      role: 'accent',
      radius: 0.1,
      position: [0.44, 0.6, 0.14],
      scale: [0.85, 1.35, 0.45],
      rotation: [0.0, 0.0, -24.0],
      opacity: 0.95,
    },
    {
      id: 'body',
      kind: 'puff',
      role: 'body',
      radius: 0.72,
      position: [0.0, 0.0, 0.0],
      scale: [1.05, 0.92, 0.9],
      opacity: 0.94,
    },
    {
      id: 'face',
      kind: 'puff',
      role: 'face',
      radius: 0.58,
      position: [0.0, -0.02, 0.32],
      scale: [1.12, 0.9, 0.78],
      opacity: 0.98,
    },
    {
      id: 'whisker-tuft-l',
      kind: 'puff',
      role: 'face',
      radius: 0.2,
      position: [-0.52, -0.08, 0.3],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.94,
    },
    {
      id: 'whisker-tuft-r',
      kind: 'puff',
      role: 'face',
      radius: 0.2,
      position: [0.52, -0.08, 0.3],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.94,
    },
    {
      id: 'tail-stem',
      kind: 'capsule',
      role: 'tail',
      radius: 0.12,
      height: 0.45,
      position: [-0.48, -0.52, -0.25],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, 42.0],
      opacity: 0.88,
    },
    {
      id: 'tail-tip',
      kind: 'sphere',
      role: 'tail',
      radius: 0.13,
      position: [-0.72, -0.28, -0.24],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.9,
    },
  ],
  faceLayout: {
    eyeLeft: { x: -0.23, y: 0.06, z: 0.8 },
    eyeRight: { x: 0.23, y: 0.06, z: 0.8 },
    eyeSize: 0.17,
    pupilSize: 0.05,
    highlightOpacity: 0.96,
    mouthStyle: 'cat',
    mouthSize: 0.3,
    cheekOpacity: 0.48,
  },
  presets: [
    {
      id: 'default',
      name: 'Milk Cat',
      palette: {
        body: '#f5d0a9',
        face: '#fff3e0',
        back: '#c68b59',
        accent: '#ffb6c1',
      },
    },
    {
      id: 'calico',
      name: 'Mike Cat',
      palette: {
        body: '#fff8e7',
        face: '#ffffff',
        back: '#d87a3b',
        cheek: '#ffab91',
        eyeIris: '#b8860b',
        eyePupil: '#2b1d08',
        mouth: '#4e342e',
        accent: '#3e2723',
      },
    },
    {
      id: 'kuro',
      name: 'Kuro Neko',
      palette: {
        body: '#2f2a38',
        face: '#433d52',
        back: '#1c1824',
        cheek: '#7e57c2',
        eyeIris: '#ffd54f',
        eyePupil: '#1a1200',
        mouth: '#e0d7f5',
        accent: '#f48fb1',
      },
      faceLayout: {
        eyeSize: 0.18,
        pupilSize: 0.04,
        highlightOpacity: 1.0,
        cheekOpacity: 0.35,
      },
    },
  ],
}

export const CREO_MOCHI_TYPE: CharacterType = {
  schemaVersion: 1,
  typeId: 'creo-mochi',
  name: 'Creo Mochi',
  description: 'ぽってり低重心のもちフォルムキャラクター',
  shader: 'matte',
  scale: 4.6,
  defaultPalette: {
    body: '#fff8f0',
    face: '#ffffff',
    back: '#e6d7c8',
    cheek: '#ff9aa2',
    eyeIris: '#4e342e',
    eyePupil: '#1b110f',
    mouth: '#5d4037',
    accent: '#7cb342',
  },
  cloud: {
    size: 1.15,
    spread: 1.05,
    opacity: 0.99,
    softness: 0.06,
    motion: 0.03,
    speed: 0.9,
  },
  parts: [
    {
      id: 'back-cushion',
      kind: 'ellipsoid',
      role: 'back',
      radius: 0.78,
      position: [0.0, -0.18, -0.22],
      scale: [1.25, 0.72, 0.85],
      opacity: 0.92,
    },
    {
      id: 'body-base',
      kind: 'ellipsoid',
      role: 'body',
      radius: 0.82,
      position: [0.0, -0.12, 0.0],
      scale: [1.22, 0.78, 0.95],
      opacity: 0.98,
    },
    {
      id: 'face-front',
      kind: 'ellipsoid',
      role: 'face',
      radius: 0.64,
      position: [0.0, -0.06, 0.28],
      scale: [1.12, 0.82, 0.75],
      opacity: 1.0,
    },
    {
      id: 'cheek-puff-l',
      kind: 'sphere',
      role: 'face',
      radius: 0.22,
      position: [-0.52, -0.22, 0.24],
      scale: [1.15, 0.85, 0.85],
      opacity: 0.96,
    },
    {
      id: 'cheek-puff-r',
      kind: 'sphere',
      role: 'face',
      radius: 0.22,
      position: [0.52, -0.22, 0.24],
      scale: [1.15, 0.85, 0.85],
      opacity: 0.96,
    },
    {
      id: 'top-stem',
      kind: 'capsule',
      role: 'accent',
      radius: 0.05,
      height: 0.16,
      position: [0.0, 0.54, 0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, -10.0],
      opacity: 1.0,
    },
    {
      id: 'top-leaf',
      kind: 'ellipsoid',
      role: 'accent',
      radius: 0.14,
      position: [0.14, 0.62, 0.04],
      scale: [1.35, 0.55, 0.7],
      rotation: [0.0, 0.0, 24.0],
      opacity: 0.98,
    },
  ],
  faceLayout: {
    eyeLeft: { x: -0.22, y: 0.02, z: 0.78 },
    eyeRight: { x: 0.22, y: 0.02, z: 0.78 },
    eyeSize: 0.14,
    pupilSize: 0.05,
    highlightOpacity: 0.92,
    mouthStyle: 'dot',
    mouthSize: 0.22,
    cheekOpacity: 0.55,
  },
  presets: [
    {
      id: 'default',
      name: 'Shiro Mochi',
      palette: {
        body: '#fff8f0',
        face: '#ffffff',
        back: '#e6d7c8',
        accent: '#7cb342',
      },
    },
    {
      id: 'matcha',
      name: 'Matcha Mochi',
      palette: {
        body: '#8bc34a',
        face: '#c5e1a5',
        back: '#558b2f',
        cheek: '#f48fb1',
        eyeIris: '#33691e',
        eyePupil: '#1b3a0f',
        mouth: '#33691e',
        accent: '#fff59d',
      },
      faceLayout: {
        mouthStyle: 'smile',
        mouthSize: 0.26,
        cheekOpacity: 0.45,
      },
    },
    {
      id: 'ichigo',
      name: 'Ichigo Daifuku',
      palette: {
        body: '#fce4ec',
        face: '#fff5f8',
        back: '#f48fb1',
        cheek: '#ff80ab',
        eyeIris: '#880e4f',
        eyePupil: '#3e0422',
        mouth: '#ad1457',
        accent: '#e53935',
      },
      faceLayout: {
        mouthStyle: 'smile',
        mouthSize: 0.28,
        cheekOpacity: 0.65,
      },
    },
  ],
}

export const CREO_STAR_TYPE: CharacterType = {
  schemaVersion: 1,
  typeId: 'creo-star',
  name: 'Creo Star',
  description: '5つの光条を持つ星型スピリットキャラクター',
  shader: 'glossy',
  scale: 4.4,
  defaultPalette: {
    body: '#ffd54f',
    face: '#fff8e1',
    back: '#ff8f00',
    cheek: '#ffab91',
    eyeIris: '#4a148c',
    eyePupil: '#1a0033',
    mouth: '#5d4037',
    accent: '#fffde7',
  },
  cloud: {
    size: 1.1,
    spread: 1.15,
    opacity: 0.98,
    softness: 0.22,
    motion: 0.05,
    speed: 1.5,
  },
  parts: [
    {
      id: 'halo-back',
      kind: 'puff',
      role: 'back-light',
      radius: 0.72,
      position: [0.0, 0.0, -0.32],
      scale: [1.05, 1.05, 0.6],
      opacity: 0.65,
    },
    {
      id: 'core',
      kind: 'sphere',
      role: 'body',
      radius: 0.58,
      position: [0.0, 0.0, 0.0],
      scale: [1.02, 1.02, 0.82],
      opacity: 0.98,
    },
    {
      id: 'ray-top',
      kind: 'capsule',
      role: 'body',
      radius: 0.2,
      height: 0.46,
      position: [0.0, 0.62, -0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, 0.0],
      opacity: 0.98,
    },
    {
      id: 'ray-top-right',
      kind: 'capsule',
      role: 'body',
      radius: 0.2,
      height: 0.46,
      position: [0.59, 0.19, -0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, -72.0],
      opacity: 0.98,
    },
    {
      id: 'ray-bottom-right',
      kind: 'capsule',
      role: 'body',
      radius: 0.2,
      height: 0.46,
      position: [0.36, -0.5, -0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, -144.0],
      opacity: 0.98,
    },
    {
      id: 'ray-bottom-left',
      kind: 'capsule',
      role: 'body',
      radius: 0.2,
      height: 0.46,
      position: [-0.36, -0.5, -0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, 144.0],
      opacity: 0.98,
    },
    {
      id: 'ray-top-left',
      kind: 'capsule',
      role: 'body',
      radius: 0.2,
      height: 0.46,
      position: [-0.59, 0.19, -0.02],
      scale: [1.0, 1.0, 1.0],
      rotation: [0.0, 0.0, 72.0],
      opacity: 0.98,
    },
    {
      id: 'face',
      kind: 'sphere',
      role: 'face',
      radius: 0.48,
      position: [0.0, 0.0, 0.24],
      scale: [1.05, 1.0, 0.72],
      opacity: 1.0,
    },
    {
      id: 'sparkle-tr',
      kind: 'sphere',
      role: 'accent',
      radius: 0.1,
      position: [0.68, 0.68, 0.18],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.9,
    },
    {
      id: 'sparkle-bl',
      kind: 'sphere',
      role: 'accent',
      radius: 0.07,
      position: [-0.72, -0.32, 0.15],
      scale: [1.0, 1.0, 1.0],
      opacity: 0.85,
    },
  ],
  faceLayout: {
    eyeLeft: { x: -0.18, y: 0.04, z: 0.64 },
    eyeRight: { x: 0.18, y: 0.04, z: 0.64 },
    eyeSize: 0.15,
    pupilSize: 0.05,
    highlightOpacity: 0.98,
    mouthStyle: 'smile',
    mouthSize: 0.28,
    cheekOpacity: 0.45,
  },
  presets: [
    {
      id: 'default',
      name: 'Gold Star',
      palette: {
        body: '#ffd54f',
        face: '#fff8e1',
        back: '#ff8f00',
        accent: '#fffde7',
      },
    },
    {
      id: 'aurora',
      name: 'Aurora Star',
      palette: {
        body: '#4dd0e1',
        face: '#e0f7fa',
        back: '#5c6bc0',
        cheek: '#ce93d8',
        eyeIris: '#1a237e',
        eyePupil: '#0a0e3a',
        mouth: '#283593',
        accent: '#b2ebf2',
      },
      faceLayout: {
        highlightOpacity: 1.0,
        cheekOpacity: 0.4,
      },
    },
    {
      id: 'nova',
      name: 'Nova Star',
      palette: {
        body: '#ff7043',
        face: '#ffe0b2',
        back: '#c62828',
        cheek: '#ffab91',
        eyeIris: '#bf360c',
        eyePupil: '#3e0a00',
        mouth: '#6d1b00',
        accent: '#fff176',
      },
      faceLayout: {
        eyeSize: 0.16,
        mouthStyle: 'smile',
        mouthSize: 0.32,
        cheekOpacity: 0.55,
      },
    },
  ],
}

export const BUILTIN_CHARACTER_CATALOG: readonly CharacterType[] = [
  CREO_CLOUD_TYPE,
  CREO_CAT_TYPE,
  CREO_MOCHI_TYPE,
  CREO_STAR_TYPE,
]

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

function validatePartialFaceLayout(
  raw: unknown,
  prefix: string,
  errors: string[],
): Partial<CharacterFaceLayout> | undefined {
  if (!isRecord(raw)) {
    errors.push(`${prefix} must be an object`)
    return undefined
  }
  for (const k of Object.keys(raw)) {
    if (!FACE_LAYOUT_KEYS.has(k)) {
      errors.push(`${prefix}.${k} is unknown`)
    }
  }
  const copyVec = (v: Vec3Object): Vec3Object => ({ x: v.x, y: v.y, z: v.z })
  const out: Partial<CharacterFaceLayout> = {}
  for (const vecKey of [
    'eyeLeft',
    'eyeRight',
    'mouthPosition',
    'cheekLeft',
    'cheekRight',
  ] as const) {
    if (raw[vecKey] !== undefined) {
      if (!isVec3Object(raw[vecKey])) {
        errors.push(`${prefix}.${vecKey} must be {x, y, z}`)
      } else {
        out[vecKey] = copyVec(raw[vecKey])
      }
    }
  }
  for (const posKey of ['eyeSize', 'pupilSize', 'mouthSize'] as const) {
    if (raw[posKey] !== undefined) {
      if (!isFiniteNumber(raw[posKey]) || raw[posKey] <= 0 || raw[posKey] > 5) {
        errors.push(`${prefix}.${posKey} must be in (0, 5]`)
      } else {
        out[posKey] = raw[posKey]
      }
    }
  }
  for (const unitKey of ['highlightOpacity', 'cheekOpacity'] as const) {
    if (raw[unitKey] !== undefined) {
      if (!isFiniteNumber(raw[unitKey]) || raw[unitKey] < 0 || raw[unitKey] > 1) {
        errors.push(`${prefix}.${unitKey} must be in [0, 1]`)
      } else {
        out[unitKey] = raw[unitKey]
      }
    }
  }
  if (raw.mouthStyle !== undefined) {
    if (typeof raw.mouthStyle !== 'string' || !VALID_MOUTH_STYLES.has(raw.mouthStyle)) {
      errors.push(`${prefix}.mouthStyle must be smile | cat | line | dot`)
    } else {
      out.mouthStyle = raw.mouthStyle as MouthStyle
    }
  }
  return out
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
    errors.push('shader must be fluffy | smooth | matte | glossy | toon')
  }
  if (!isFiniteNumber(input.scale) || input.scale <= 0 || input.scale > 50) {
    errors.push('scale must be a positive finite number <= 50')
  }

  let cleanPalette: CharacterPalette | undefined
  const pal = input.defaultPalette
  if (!isRecord(pal)) {
    errors.push('defaultPalette must be an object')
  } else {
    for (const key of PALETTE_REQUIRED_KEYS) {
      if (!isValidHexColor(pal[key])) {
        errors.push(`defaultPalette.${key} must be a #RRGGBB hex color`)
      }
    }
    if (pal.accent !== undefined && !isValidHexColor(pal.accent)) {
      errors.push('defaultPalette.accent must be a #RRGGBB hex color when provided')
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
        ...(pal.accent !== undefined ? { accent: pal.accent as string } : {}),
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
      if (part.height !== undefined && (!isFiniteNumber(part.height) || part.height <= 0)) {
        errors.push(`parts[${idx}].height must be > 0 when provided`)
      }
      if (part.length !== undefined && (!isFiniteNumber(part.length) || part.length <= 0)) {
        errors.push(`parts[${idx}].length must be > 0 when provided`)
      }
      if (part.rotation !== undefined && !isVec3Tuple(part.rotation)) {
        errors.push(`parts[${idx}].rotation must be [rx, ry, rz] in degrees when provided`)
      }
      if (errors.length === 0) {
        const pos = part.position as Vec3Tuple
        const scl = part.scale as Vec3Tuple
        const rot = part.rotation as Vec3Tuple | undefined
        cleanParts.push({
          id: part.id as string,
          kind: part.kind as CharacterPartKind,
          role: part.role as CharacterPartRole,
          radius: part.radius as number,
          position: [pos[0], pos[1], pos[2]],
          scale: [scl[0], scl[1], scl[2]],
          opacity: part.opacity as number,
          ...(part.height !== undefined ? { height: part.height as number } : {}),
          ...(part.length !== undefined ? { length: part.length as number } : {}),
          ...(rot ? { rotation: [rot[0], rot[1], rot[2]] } : {}),
        })
      }
    })
  }

  let cleanFaceLayout: CharacterFaceLayout | undefined
  const fl = input.faceLayout
  if (!isRecord(fl)) {
    errors.push('faceLayout must be an object')
  } else {
    for (const k of Object.keys(fl)) {
      if (!FACE_LAYOUT_KEYS.has(k)) {
        errors.push(`faceLayout.${k} is unknown`)
      }
    }
    if (!isVec3Object(fl.eyeLeft)) errors.push('faceLayout.eyeLeft must be {x, y, z}')
    if (!isVec3Object(fl.eyeRight)) errors.push('faceLayout.eyeRight must be {x, y, z}')
    if (!isFiniteNumber(fl.eyeSize) || fl.eyeSize <= 0 || fl.eyeSize > 5) {
      errors.push('faceLayout.eyeSize must be in (0, 5]')
    }
    if (!isFiniteNumber(fl.pupilSize) || fl.pupilSize <= 0 || fl.pupilSize > 5) {
      errors.push('faceLayout.pupilSize must be in (0, 5]')
    }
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
    if (!isFiniteNumber(fl.mouthSize) || fl.mouthSize <= 0 || fl.mouthSize > 5) {
      errors.push('faceLayout.mouthSize must be in (0, 5]')
    }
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
              if (!(PALETTE_ALL_KEYS as readonly string[]).includes(k)) {
                errors.push(`presets[${idx}].palette.${k} is unknown`)
              } else if (!isValidHexColor(pr.palette[k])) {
                errors.push(`presets[${idx}].palette.${k} must be #RRGGBB`)
              } else {
                presetPalette[k as keyof CharacterPalette] = pr.palette[k] as string
              }
            }
          }
        }
        let presetFaceLayout: Partial<CharacterFaceLayout> | undefined
        if (pr.faceLayout !== undefined) {
          presetFaceLayout = validatePartialFaceLayout(
            pr.faceLayout,
            `presets[${idx}].faceLayout`,
            errors,
          )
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
            ...(presetFaceLayout ? { faceLayout: presetFaceLayout } : {}),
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
