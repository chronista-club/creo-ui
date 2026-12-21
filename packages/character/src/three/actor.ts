import * as THREE from 'three'
import {
  type AttentionState,
  createAttentionState,
  type PointerSample,
  stepAttention,
} from '../attention'
import {
  BUILTIN_CHARACTER_CATALOG,
  type CharacterPartSpec,
  type CharacterType,
  findCharacterType,
} from '../catalog'
import {
  type ComposedCharacterFrame,
  composeCharacterFrame,
  defaultEnvironmentProfile,
  type EnvironmentProfile,
} from '../composer'
import {
  createEmotionState,
  type EmotionState,
  type MoodInput,
  setEmotionMood,
  stepEmotion,
  triggerEmotionImpulse,
} from '../emotion'
import { defaultFace } from '../faceModel'
import {
  type CreoPersona,
  type CUStyle,
  createRng,
  getTimeOfDay,
  normalizePersona,
  resolveMotion,
} from '../persona'
import {
  type ArrivalVariant,
  createPresenceState,
  type PresenceAxisState,
  stepPresence,
} from '../presence'
import { resolvePartRoleColor } from '../svgModel'
import { createFaceRig, type FaceRig } from './faceRig'
import { createFluffyMaterial } from './fluffyMaterial'

export interface CharacterActorOptions {
  catalog?: readonly CharacterType[]
  characterType?: CharacterType
  arrivalVariant?: ArrivalVariant
  spawnY?: number
  targetY?: number
  environment?: Partial<EnvironmentProfile>
  todProvider?: () => number
}

export interface CharacterActorState {
  persona: CreoPersona
  characterType: CharacterType
  presence: PresenceAxisState
  emotion: EmotionState
  attention: AttentionState
}

export interface CharacterActor {
  group: THREE.Group
  step(dt: number, pointer?: PointerSample): ComposedCharacterFrame
  update(time: number): void
  setPersona(next: CreoPersona | CUStyle, catalog?: readonly CharacterType[]): void
  setMood(mood: MoodInput | null): void
  triggerClick(): void
  notifyTabReturned(): void
  setEnvironment(env: Partial<EnvironmentProfile>): void
  getState(): CharacterActorState
  dispose(): void
}

export type CRKun = CharacterActor

export interface CRKunSpawnOptions {
  spawnY?: number
  targetY?: number
  riseDuration?: number
  debug?: boolean
}

interface BuiltPartEntry {
  spec: CharacterPartSpec
  mesh: THREE.Mesh
  material: THREE.ShaderMaterial
  geometry: THREE.BufferGeometry
  baseRotZ: number
}

function buildGeometryForPart(spec: CharacterPartSpec): THREE.BufferGeometry {
  if (spec.kind === 'capsule') {
    return new THREE.CapsuleGeometry(spec.radius, spec.height ?? spec.length ?? spec.radius, 12, 20)
  }
  const segs = spec.radius >= 0.4 ? 24 : 14
  return new THREE.SphereGeometry(spec.radius, segs, segs)
}

export function createCharacterActor(
  initial?: CUStyle | CreoPersona,
  options?: CharacterActorOptions,
): CharacterActor {
  let catalog = options?.catalog ?? BUILTIN_CHARACTER_CATALOG
  let persona = normalizePersona(initial, catalog)
  let characterType = options?.characterType ?? findCharacterType(persona.typeId, catalog)
  let environment: EnvironmentProfile = {
    ...defaultEnvironmentProfile,
    ...(options?.environment ?? {}),
  }
  const getTod = options?.todProvider ?? (() => getTimeOfDay())

  let presence = createPresenceState({
    variant: options?.arrivalVariant ?? 'first',
    spawnY: options?.spawnY ?? -1.2,
    targetY: options?.targetY ?? 0,
    initialPhase: environment.reducedMotion ? 'present' : 'arriving',
  })
  let emotion = createEmotionState(persona.temperament)
  let attention = createAttentionState()

  let rng = createRng(persona.seed)
  let motion = resolveMotion(persona)
  let elapsedSec = 0
  let lastUpdateTime: number | null = null
  let pendingClick = false
  let pendingTabReturned = false

  let blinkRemainingSec = 0
  let nextBlinkInSec =
    motion.blink.intervalMin + rng() * (motion.blink.intervalMax - motion.blink.intervalMin)

  const group = new THREE.Group()
  let partEntries: BuiltPartEntry[] = []
  const faceRig: FaceRig = createFaceRig(defaultFace(persona.style, characterType.faceLayout))

  const disposeParts = () => {
    for (const entry of partEntries) {
      group.remove(entry.mesh)
      entry.geometry.dispose()
      entry.material.dispose()
    }
    partEntries = []
  }

  const rebuildParts = () => {
    disposeParts()
    for (const spec of characterType.parts) {
      const color = resolvePartRoleColor(spec.role, persona, characterType)
      const material = createFluffyMaterial(color, spec.opacity, characterType.shader)
      const geometry = buildGeometryForPart(spec)
      const mesh = new THREE.Mesh(geometry, material)
      mesh.position.set(spec.position[0], spec.position[1], spec.position[2])
      mesh.scale.set(spec.scale[0], spec.scale[1], spec.scale[2])
      const rx = THREE.MathUtils.degToRad(spec.rotation?.[0] ?? 0)
      const ry = THREE.MathUtils.degToRad(spec.rotation?.[1] ?? 0)
      const rz = THREE.MathUtils.degToRad(spec.rotation?.[2] ?? 0)
      mesh.rotation.set(rx, ry, rz)
      group.add(mesh)
      partEntries.push({ spec, mesh, material, geometry, baseRotZ: rz })
    }
    // Keep faceRig attached on top
    if (!group.children.includes(faceRig.group)) {
      group.add(faceRig.group)
    }
  }

  const refreshPartColors = () => {
    for (const entry of partEntries) {
      const color = resolvePartRoleColor(entry.spec.role, persona, characterType)
      entry.material.uniforms.uColor?.value.set(color)
    }
  }

  rebuildParts()
  group.scale.setScalar(persona.style.scale || characterType.scale)
  group.position.set(0, presence.y, 0)
  faceRig.group.visible = presence.faceVisible

  const step = (dt: number, pointer?: PointerSample): ComposedCharacterFrame => {
    const safeDt = Number.isFinite(dt) && dt >= 0 ? dt : 0
    elapsedSec += Math.min(safeDt, 2)
    const tod = getTod()

    // Blink scheduler (deterministic, no setTimeout leaks)
    if (blinkRemainingSec > 0) {
      blinkRemainingSec = Math.max(0, blinkRemainingSec - safeDt)
    } else {
      nextBlinkInSec -= safeDt
      if (nextBlinkInSec <= 0) {
        blinkRemainingSec = motion.blink.durationMs / 1000
        nextBlinkInSec =
          motion.blink.intervalMin + rng() * (motion.blink.intervalMax - motion.blink.intervalMin)
      }
    }

    const effectivePointer: PointerSample = {
      inside: pointer?.inside ?? false,
      x: pointer?.x ?? 0,
      y: pointer?.y ?? 0,
      clicked: Boolean(pointer?.clicked || pendingClick),
      tabReturned: Boolean(pointer?.tabReturned || pendingTabReturned),
    }

    if (effectivePointer.clicked) {
      emotion = triggerEmotionImpulse(emotion, {
        kimochi: 0.22,
        tension: 0.15,
      })
    }
    pendingClick = false
    pendingTabReturned = false

    presence = stepPresence(presence, safeDt, { reducedMotion: environment.reducedMotion })
    emotion = stepEmotion(emotion, safeDt, persona.temperament, { tod })
    attention = stepAttention(attention, safeDt, persona.temperament, effectivePointer)

    const frame = composeCharacterFrame({
      persona,
      characterType,
      presence,
      emotion,
      attention,
      environment,
      time: elapsedSec,
      tod,
      blinkCover: blinkRemainingSec > 0 ? 1 : 0,
    })

    // Apply composed frame onto Three.js scene graph
    group.scale.setScalar(frame.bodyScale)
    group.position.y = frame.bodyPositionY
    group.rotation.set(frame.bodyRotationX, frame.bodyRotationY, frame.bodyRotationZ)

    let tailIndex = 0
    for (const entry of partEntries) {
      const u = entry.material.uniforms
      if (u.uTime) u.uTime.value = elapsedSec
      if (u.uOpacity) u.uOpacity.value = entry.spec.opacity * frame.bodyOpacity
      if (u.uTransmittance) u.uTransmittance.value = frame.transmittance
      if (u.uNoiseAmp) {
        u.uNoiseAmp.value =
          characterType.shader === 'fluffy'
            ? frame.noiseAmp
            : characterType.shader === 'smooth'
              ? 0
              : frame.noiseAmp * 0.25
      }

      if (entry.spec.role === 'tail') {
        if (tailIndex === 0) {
          entry.mesh.rotation.z = entry.baseRotZ + frame.tailRotationZ
        } else {
          entry.mesh.rotation.z = entry.baseRotZ + frame.tailTipRotationZ
          entry.mesh.position.x = entry.spec.position[0] + frame.tailTipOffsetX
        }
        tailIndex++
      }
    }

    faceRig.group.visible = frame.faceVisible
    faceRig.group.scale.setScalar(frame.faceScale)
    faceRig.apply(frame.face)
    faceRig.setGaze(frame.gazeX, frame.gazeY)
    faceRig.setLidCover(frame.lidCover > 0 ? frame.lidCover : null)
    faceRig.setCheekPulse(frame.cheekPulse)

    return frame
  }

  return {
    group,
    step,
    update(time: number) {
      const dt = lastUpdateTime === null ? Math.max(0, time) : Math.max(0, time - lastUpdateTime)
      lastUpdateTime = time
      step(dt)
    },
    setPersona(next, nextCatalog) {
      if (nextCatalog) catalog = nextCatalog
      const prevTypeId = characterType.typeId
      const prevSeed = persona.seed
      persona = normalizePersona(next, catalog)
      characterType = findCharacterType(persona.typeId, catalog)
      motion = resolveMotion(persona)
      if (persona.seed !== prevSeed) {
        rng = createRng(persona.seed)
      }
      if (characterType.typeId !== prevTypeId) {
        rebuildParts()
      } else {
        refreshPartColors()
      }
      step(0)
    },
    setMood(mood) {
      emotion = setEmotionMood(emotion, mood)
    },
    triggerClick() {
      pendingClick = true
      step(0.016, { inside: true, x: 0, y: 0, clicked: true })
    },
    notifyTabReturned() {
      pendingTabReturned = true
      if (presence.phase === 'arriving') {
        presence = stepPresence(presence, 10, { reducedMotion: environment.reducedMotion })
      }
    },
    setEnvironment(env) {
      environment = { ...environment, ...env }
    },
    getState() {
      return {
        persona,
        characterType,
        presence,
        emotion,
        attention,
      }
    },
    dispose() {
      disposeParts()
      group.remove(faceRig.group)
      faceRig.dispose()
    },
  }
}

export function createCreoKun(initial?: CUStyle | CreoPersona, options?: CRKunSpawnOptions): CRKun {
  return createCharacterActor(initial, {
    arrivalVariant: 'first',
    spawnY: options?.spawnY ?? 0,
    targetY: options?.targetY ?? 0,
  })
}
