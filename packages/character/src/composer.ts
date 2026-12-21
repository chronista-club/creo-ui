import type { AttentionState } from './attention'
import type { CharacterType } from './catalog'
import type { EmotionState } from './emotion'
import { defaultFace, deriveEmotionalFace, type FaceParams } from './faceModel'
import { type CreoPersona, resolveMotion } from './persona'
import type { PresenceAxisState } from './presence'

export interface EnvironmentProfile {
  reducedMotion: boolean
  lowPower: boolean
  webgl: boolean
}

export const defaultEnvironmentProfile: EnvironmentProfile = {
  reducedMotion: false,
  lowPower: false,
  webgl: true,
}

export interface ComposeCharacterInput {
  persona: CreoPersona
  characterType: CharacterType
  presence: PresenceAxisState
  emotion: EmotionState
  attention: AttentionState
  environment?: EnvironmentProfile
  time: number
  tod: number
  blinkCover?: number
}

export interface ComposedCharacterFrame {
  bodyPositionY: number
  bodyRotationX: number
  bodyRotationY: number
  bodyRotationZ: number
  bodyScale: number
  bodyOpacity: number
  transmittance: number
  noiseAmp: number
  tailRotationZ: number
  tailTipRotationZ: number
  tailTipOffsetX: number
  gazeX: number
  gazeY: number
  lidCover: number
  cheekPulse: number
  faceVisible: boolean
  faceScale: number
  face: FaceParams
}

export function composeCharacterFrame(input: ComposeCharacterInput): ComposedCharacterFrame {
  const { persona, characterType, presence, emotion, attention, time, tod } = input
  const env = input.environment ?? defaultEnvironmentProfile
  const motion = resolveMotion(persona)

  // 段 6: prefers-reduced-motion / 低性能端末では動きの振幅と速さを静かに抑える (spec 原則 7)
  const motionScale = env.reducedMotion ? 0.08 : env.lowPower ? 0.45 : 1.0
  const freqScale = env.reducedMotion ? 0.35 : env.lowPower ? 0.7 : 1.0

  // 感情の現在座標 (テンション) によるライブ呼吸倍率
  const liveEnergy = 0.65 + emotion.current.tension * 0.7
  const isNight = tod > motion.night.after || tod < motion.night.before

  const breathSpeed =
    (isNight ? motion.breath.nightSpeed : motion.breath.daySpeed) * liveEnergy * freqScale
  const breathOffset =
    presence.phase === 'present'
      ? Math.sin(time * breathSpeed) * motion.breath.amp * 0.18 * motionScale
      : 0

  const swaySpeed =
    (isNight ? motion.sway.nightSpeed : motion.sway.daySpeed) * liveEnergy * freqScale
  const swayZ = Math.sin(time * swaySpeed) * motion.sway.ampZ * motionScale + presence.greetTilt
  const swayX = Math.sin(time * swaySpeed * 0.7) * motion.sway.ampX * motionScale

  const tailSpeed = motion.tail.speed * liveEnergy * freqScale
  const tailRotationZ = Math.sin(time * tailSpeed) * motion.tail.amp * motionScale
  const tailTipRotationZ = Math.sin(time * tailSpeed + 0.5) * motion.tail.tipAmp * motionScale
  const tailTipOffsetX = Math.sin(time * tailSpeed) * motion.tail.tipShift * motionScale

  const idleGazeX = Math.sin(time * motion.gaze.speedX * freqScale) * motion.gaze.ampX * motionScale
  const idleGazeY =
    Math.sin(time * motion.gaze.speedY * freqScale + 1) * motion.gaze.ampY * motionScale

  const baseNoise = isNight ? motion.noise.night : motion.noise.day
  const noiseAmp = baseNoise * (0.7 + emotion.current.tension * 0.6) * motionScale

  const baseFace = defaultFace(persona.style, characterType.faceLayout)
  const emotionalFace = deriveEmotionalFace(baseFace, emotion.current, attention)
  const blinkCover = input.blinkCover ?? 0
  const lidCover = Math.max(emotionalFace.eye.lid.cover, blinkCover)

  const cheekPulse =
    Math.sin(time * motion.cheek.speed * freqScale) * motion.cheek.amp * 0.5 * motionScale

  return {
    bodyPositionY: presence.y + breathOffset,
    bodyRotationX: swayX + attention.headPitch,
    bodyRotationY: attention.headYaw,
    bodyRotationZ: swayZ,
    bodyScale: persona.style.scale || characterType.scale,
    bodyOpacity: presence.opacity * motion.intro.opacity,
    transmittance:
      motion.intro.transmittance + presence.transmittanceBoost * motion.intro.transmittanceBoost,
    noiseAmp,
    tailRotationZ,
    tailTipRotationZ,
    tailTipOffsetX,
    gazeX: idleGazeX + attention.gazeX * (env.reducedMotion ? 0.5 : 1),
    gazeY: idleGazeY + attention.gazeY * (env.reducedMotion ? 0.5 : 1),
    lidCover,
    cheekPulse,
    faceVisible: presence.faceVisible,
    faceScale: presence.faceScale,
    face: emotionalFace,
  }
}
