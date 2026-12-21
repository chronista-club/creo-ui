export type PresencePhase = 'arriving' | 'present' | 'leaving' | 'away'

export type PresenceBeat = 'none' | 'rise' | 'reveal' | 'greet' | 'settled'

export type ArrivalVariant = 'first' | 'revisit' | 'reenter'

export interface PresenceDurations {
  rise: number
  reveal: number
  greet: number
  leave: number
}

export const PRESENCE_TIMINGS: Record<ArrivalVariant, PresenceDurations> = {
  first: { rise: 1.6, reveal: 0.4, greet: 0.5, leave: 0.45 },
  revisit: { rise: 0.65, reveal: 0.22, greet: 0.25, leave: 0.35 },
  reenter: { rise: 0.38, reveal: 0.15, greet: 0.15, leave: 0.3 },
}

export interface PresenceAxisState {
  phase: PresencePhase
  beat: PresenceBeat
  variant: ArrivalVariant
  elapsed: number
  spawnY: number
  targetY: number
  y: number
  opacity: number
  transmittanceBoost: number
  faceVisible: boolean
  faceScale: number
  greetTilt: number
}

export interface CreatePresenceOptions {
  variant?: ArrivalVariant
  spawnY?: number
  targetY?: number
  initialPhase?: 'arriving' | 'present' | 'away'
}

export interface MinimalStorage {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
}

export const DEFAULT_VISITED_STORAGE_KEY = 'creo:character:visited:v1'

export function resolveArrivalVariant(
  storage?: MinimalStorage | null,
  key = DEFAULT_VISITED_STORAGE_KEY,
  markNow = true,
): ArrivalVariant {
  if (!storage) return 'revisit'
  try {
    const seen = storage.getItem(key)
    if (seen) return 'revisit'
    if (markNow) storage.setItem(key, '1')
    return 'first'
  } catch {
    return 'revisit'
  }
}

export function createPresenceState(options?: CreatePresenceOptions): PresenceAxisState {
  const variant = options?.variant ?? 'first'
  const spawnY = options?.spawnY ?? -1.2
  const targetY = options?.targetY ?? 0
  const initialPhase = options?.initialPhase ?? 'arriving'

  if (initialPhase === 'present') {
    return {
      phase: 'present',
      beat: 'settled',
      variant,
      elapsed: 0,
      spawnY,
      targetY,
      y: targetY,
      opacity: 1,
      transmittanceBoost: 0,
      faceVisible: true,
      faceScale: 1,
      greetTilt: 0,
    }
  }

  if (initialPhase === 'away') {
    return {
      phase: 'away',
      beat: 'none',
      variant,
      elapsed: 0,
      spawnY,
      targetY,
      y: spawnY,
      opacity: 0,
      transmittanceBoost: 1,
      faceVisible: false,
      faceScale: 0,
      greetTilt: 0,
    }
  }

  return {
    phase: 'arriving',
    beat: 'rise',
    variant,
    elapsed: 0,
    spawnY,
    targetY,
    y: spawnY,
    opacity: 0,
    transmittanceBoost: 1,
    faceVisible: false,
    faceScale: 0,
    greetTilt: 0,
  }
}

function smoothstep01(t: number): number {
  const c = Math.max(0, Math.min(1, t))
  return c * c * (3 - 2 * c)
}

export function requestPresenceLeave(state: PresenceAxisState): PresenceAxisState {
  if (state.phase === 'away' || state.phase === 'leaving') return state
  return {
    ...state,
    phase: 'leaving',
    beat: 'none',
    elapsed: 0,
  }
}

export function requestPresenceEnter(
  state: PresenceAxisState,
  variant: ArrivalVariant = 'reenter',
): PresenceAxisState {
  if (state.phase === 'present' || state.phase === 'arriving') return state
  return createPresenceState({
    variant,
    spawnY: state.spawnY,
    targetY: state.targetY,
    initialPhase: 'arriving',
  })
}

export function stepPresence(
  state: PresenceAxisState,
  dt: number,
  options?: { reducedMotion?: boolean },
): PresenceAxisState {
  const safeDt = Number.isFinite(dt) && dt > 0 ? dt : 0
  if (options?.reducedMotion) {
    if (state.phase === 'arriving') {
      return {
        ...state,
        phase: 'present',
        beat: 'settled',
        elapsed: 0,
        y: state.targetY,
        opacity: 1,
        transmittanceBoost: 0,
        faceVisible: true,
        faceScale: 1,
        greetTilt: 0,
      }
    }
    if (state.phase === 'leaving') {
      return {
        ...state,
        phase: 'away',
        beat: 'none',
        elapsed: 0,
        y: state.spawnY,
        opacity: 0,
        transmittanceBoost: 1,
        faceVisible: false,
        faceScale: 0,
        greetTilt: 0,
      }
    }
    return state
  }

  const timings = PRESENCE_TIMINGS[state.variant]

  if (state.phase === 'present' || state.phase === 'away') {
    return state
  }

  if (state.phase === 'leaving') {
    const elapsed = state.elapsed + safeDt
    if (elapsed >= timings.leave) {
      return {
        ...state,
        phase: 'away',
        beat: 'none',
        elapsed: timings.leave,
        y: state.spawnY,
        opacity: 0,
        transmittanceBoost: 1,
        faceVisible: false,
        faceScale: 0,
        greetTilt: 0,
      }
    }
    const p = smoothstep01(elapsed / timings.leave)
    return {
      ...state,
      elapsed,
      y: state.targetY + (state.spawnY - state.targetY) * p * 0.4,
      opacity: 1 - p,
      transmittanceBoost: p,
      faceVisible: p < 0.7,
      faceScale: Math.max(0, 1 - p),
      greetTilt: 0,
    }
  }

  // phase === 'arriving'
  const elapsed = state.elapsed + safeDt
  const revealEnd = timings.rise + timings.reveal
  const totalIntro = revealEnd + timings.greet

  if (elapsed >= totalIntro) {
    return {
      ...state,
      phase: 'present',
      beat: 'settled',
      elapsed: totalIntro,
      y: state.targetY,
      opacity: 1,
      transmittanceBoost: 0,
      faceVisible: true,
      faceScale: 1,
      greetTilt: 0,
    }
  }

  if (elapsed < timings.rise) {
    const t = elapsed / timings.rise
    const ease = smoothstep01(t)
    const fadeT = Math.min(1, t / 0.8)
    return {
      ...state,
      beat: 'rise',
      elapsed,
      y: state.spawnY + (state.targetY - state.spawnY) * ease,
      opacity: fadeT * fadeT,
      transmittanceBoost: 1 - fadeT * fadeT,
      faceVisible: false,
      faceScale: 0,
      greetTilt: 0,
    }
  }

  if (elapsed < revealEnd) {
    const faceT = (elapsed - timings.rise) / timings.reveal
    const bounce = faceT < 0.6 ? faceT / 0.6 : 1 + Math.sin(((faceT - 0.6) / 0.4) * Math.PI) * 0.14
    return {
      ...state,
      beat: 'reveal',
      elapsed,
      y: state.targetY,
      opacity: 1,
      transmittanceBoost: 0,
      faceVisible: true,
      faceScale: bounce,
      greetTilt: 0,
    }
  }

  const greetT = (elapsed - revealEnd) / timings.greet
  const greetTilt = Math.sin(greetT * Math.PI) * 0.08
  return {
    ...state,
    beat: 'greet',
    elapsed,
    y: state.targetY + Math.sin(greetT * Math.PI) * 0.06,
    opacity: 1,
    transmittanceBoost: 0,
    faceVisible: true,
    faceScale: 1,
    greetTilt,
  }
}
