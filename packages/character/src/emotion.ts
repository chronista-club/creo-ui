import { type CreoTemperament, clamp01 } from './persona'

export type MoodInput = Partial<CreoTemperament>

export interface EmotionState {
  current: CreoTemperament
  moodOverride: MoodInput | null
}

export function createEmotionState(temperament: CreoTemperament): EmotionState {
  return {
    current: {
      kimochi: clamp01(temperament.kimochi),
      tension: clamp01(temperament.tension),
      natsuki: clamp01(temperament.natsuki),
    },
    moodOverride: null,
  }
}

export function triggerEmotionImpulse(
  state: EmotionState,
  delta: Partial<CreoTemperament>,
  temperamentSensitivity = 1,
): EmotionState {
  const s = Math.max(0.25, Math.min(2, temperamentSensitivity))
  return {
    ...state,
    current: {
      kimochi: clamp01(state.current.kimochi + (delta.kimochi ?? 0) * s),
      tension: clamp01(state.current.tension + (delta.tension ?? 0) * s),
      natsuki: clamp01(state.current.natsuki + (delta.natsuki ?? 0) * s),
    },
  }
}

export function setEmotionMood(state: EmotionState, mood: MoodInput | null): EmotionState {
  if (mood === null) {
    return { ...state, moodOverride: null }
  }
  return {
    ...state,
    moodOverride: {
      ...(mood.kimochi !== undefined ? { kimochi: clamp01(mood.kimochi) } : {}),
      ...(mood.tension !== undefined ? { tension: clamp01(mood.tension) } : {}),
      ...(mood.natsuki !== undefined ? { natsuki: clamp01(mood.natsuki) } : {}),
    },
  }
}

function restingPointForTimeOfDay(base: CreoTemperament, tod: number): CreoTemperament {
  // 夜更け〜早朝 (tod > 0.88 or tod < 0.22) は同じ時間を生きる証として少しテンションが落ち着く (spec 原則 3)
  const isDeepNight = tod > 0.88 || tod < 0.22
  const nightOffset = isDeepNight ? -0.12 : 0
  return {
    kimochi: clamp01(base.kimochi),
    tension: clamp01(base.tension + nightOffset),
    natsuki: clamp01(base.natsuki),
  }
}

function approach(current: number, target: number, ratePerSec: number, dt: number): number {
  const alpha = 1 - Math.exp(-ratePerSec * dt)
  return current + (target - current) * alpha
}

export function stepEmotion(
  state: EmotionState,
  dt: number,
  temperament: CreoTemperament,
  context?: { tod?: number },
): EmotionState {
  const safeDt = Number.isFinite(dt) && dt > 0 ? Math.min(dt, 2) : 0
  if (safeDt === 0) return state

  const tod = context?.tod ?? 0.5
  const resting = restingPointForTimeOfDay(temperament, tod)
  const ov = state.moodOverride

  const targetKimochi = ov?.kimochi ?? resting.kimochi
  const targetTension = ov?.tension ?? resting.tension
  const targetNatsuki = ov?.natsuki ?? resting.natsuki

  // 軸ごとに戻る速さが異なる (design §2: 注意は速い、きもち・なつきは中程度、テンションはゆっくり)
  // ただし外部 setMood override 中は滑らかに反応できるよう追従をやや速める
  const kRate = ov?.kimochi !== undefined ? 2.2 : 0.45 + temperament.kimochi * 0.25
  const tRate = ov?.tension !== undefined ? 1.8 : 0.25 + temperament.tension * 0.2
  const nRate = ov?.natsuki !== undefined ? 2.0 : 0.4 + temperament.natsuki * 0.2

  return {
    ...state,
    current: {
      kimochi: clamp01(approach(state.current.kimochi, targetKimochi, kRate, safeDt)),
      tension: clamp01(approach(state.current.tension, targetTension, tRate, safeDt)),
      natsuki: clamp01(approach(state.current.natsuki, targetNatsuki, nRate, safeDt)),
    },
  }
}
