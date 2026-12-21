import type { JSX } from '@solidjs/web'
import { createEffect, createMemo, createSignal, onCleanup, Show, untrack } from 'solid-js'
import { createAttentionState } from '../attention'
import { BUILTIN_CHARACTER_CATALOG, type CharacterType, findCharacterType } from '../catalog'
import { composeCharacterFrame } from '../composer'
import { createEmotionState, type MoodInput, setEmotionMood, stepEmotion } from '../emotion'
import { type CreoPersona, getTimeOfDay, normalizePersona } from '../persona'
import {
  type ArrivalVariant,
  createPresenceState,
  DEFAULT_VISITED_STORAGE_KEY,
  resolveArrivalVariant,
} from '../presence'
import { mountCharacterViewport } from '../three/viewport'
import { CreoCharacterSvg } from './CreoCharacterSvg'

export interface CharacterStageController {
  setMood(mood: MoodInput | null): void
  triggerClick(): void
  isUsingFallbackSvg(): boolean
}

export interface CreoCharacterStageProps {
  persona: CreoPersona
  catalog?: readonly CharacterType[]
  mood?: MoodInput | null
  arrivalVariant?: ArrivalVariant | 'auto'
  visitedStorageKey?: string
  interactive?: boolean
  reducedMotion?: boolean
  lowPower?: boolean
  preferSvg?: boolean
  class?: string
  ariaLabel?: string
  onController?: (controller: CharacterStageController) => void
}

function detectSystemReducedMotion(): boolean {
  if (typeof window === 'undefined') return false
  try {
    return Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
  } catch {
    return false
  }
}

export function CreoCharacterStage(props: CreoCharacterStageProps): JSX.Element {
  const [sysReduced, setSysReduced] = createSignal(detectSystemReducedMotion())
  const [webglFailed, setWebglFailed] = createSignal(false)
  const [fallbackMood, setFallbackMood] = createSignal<MoodInput | null>(null)

  if (typeof window !== 'undefined' && window.matchMedia) {
    try {
      const mql = window.matchMedia('(prefers-reduced-motion: reduce)')
      const onChange = (e: MediaQueryListEvent) => setSysReduced(e.matches)
      mql.addEventListener?.('change', onChange)
      onCleanup(() => mql.removeEventListener?.('change', onChange))
    } catch {
      // Ignore matchMedia subscription errors in restricted environments
    }
  }

  const effectiveReducedMotion = createMemo(() => props.reducedMotion ?? sysReduced())
  const useSvgFallback = createMemo(() => Boolean(props.preferSvg) || webglFailed())
  const catalog = createMemo(() => props.catalog ?? BUILTIN_CHARACTER_CATALOG)
  const resolvedPersona = createMemo(() => normalizePersona(props.persona, catalog()))
  const resolvedType = createMemo(() => findCharacterType(resolvedPersona().typeId, catalog()))

  const fallbackFrame = createMemo(() => {
    const p = resolvedPersona()
    const activeMood = props.mood !== undefined ? props.mood : fallbackMood()
    let emo = createEmotionState(p.temperament)
    if (activeMood) {
      emo = stepEmotion(setEmotionMood(emo, activeMood), 1.5, p.temperament, { tod: 0.5 })
    }
    return composeCharacterFrame({
      persona: p,
      characterType: resolvedType(),
      presence: createPresenceState({ initialPhase: 'present' }),
      emotion: emo,
      attention: createAttentionState(),
      environment: {
        reducedMotion: effectiveReducedMotion(),
        lowPower: Boolean(props.lowPower),
        webgl: false,
      },
      time: 0,
      tod: getTimeOfDay(),
    })
  })

  let viewportHandle: Extract<ReturnType<typeof mountCharacterViewport>, { ok: true }> | null = null
  let hostEl: HTMLDivElement | undefined

  const cleanupViewport = () => {
    if (viewportHandle) {
      viewportHandle.dispose()
      viewportHandle = null
    }
  }
  onCleanup(cleanupViewport)

  const controller: CharacterStageController = {
    setMood(mood) {
      setFallbackMood(mood)
      viewportHandle?.setMood(mood)
    },
    triggerClick() {
      viewportHandle?.triggerClick()
    },
    isUsingFallbackSvg() {
      return useSvgFallback()
    },
  }

  createEffect(
    () => props.onController,
    (cb) => {
      cb?.(controller)
    },
  )

  const tryMountWebgl = (el: HTMLDivElement) => {
    hostEl = el
    cleanupViewport()
    if (untrack(() => Boolean(props.preferSvg))) return

    const storage =
      typeof window !== 'undefined'
        ? (() => {
            try {
              return window.localStorage
            } catch {
              return null
            }
          })()
        : null

    const arrivalProp = untrack(() => props.arrivalVariant)
    const storageKeyProp = untrack(() => props.visitedStorageKey)
    const variant: ArrivalVariant =
      !arrivalProp || arrivalProp === 'auto'
        ? resolveArrivalVariant(storage, storageKeyProp ?? DEFAULT_VISITED_STORAGE_KEY)
        : arrivalProp

    const res = mountCharacterViewport(el, {
      persona: untrack(resolvedPersona),
      catalog: untrack(catalog),
      arrivalVariant: variant,
      interactive: untrack(() => props.interactive !== false),
      environment: {
        reducedMotion: untrack(effectiveReducedMotion),
        lowPower: untrack(() => Boolean(props.lowPower)),
        webgl: true,
      },
      onWebglLost: () => {
        cleanupViewport()
        setWebglFailed(true)
      },
    })

    if (!res.ok) {
      setWebglFailed(true)
      return
    }
    viewportHandle = res
    const initialMood = untrack(() => props.mood)
    if (initialMood !== undefined) {
      res.setMood(initialMood)
    }
  }

  createEffect(
    () => [Boolean(props.preferSvg), webglFailed()] as const,
    ([prefer, failed]) => {
      if (prefer || failed) {
        cleanupViewport()
      } else if (hostEl && !viewportHandle) {
        tryMountWebgl(hostEl)
      }
    },
  )

  createEffect(
    () => [resolvedPersona(), catalog()] as const,
    ([p, cat]) => {
      viewportHandle?.setPersona(p, cat)
    },
  )

  createEffect(
    () => props.mood,
    (mood) => {
      if (mood !== undefined) {
        setFallbackMood(mood)
        viewportHandle?.setMood(mood)
      }
    },
  )

  createEffect(
    () => [effectiveReducedMotion(), Boolean(props.lowPower)] as const,
    ([reduced, low]) => {
      viewportHandle?.setEnvironment({ reducedMotion: reduced, lowPower: low })
    },
  )

  return (
    <div
      class={props.class ? `cu-char-stage ${props.class}` : 'cu-char-stage'}
      data-renderer={useSvgFallback() ? 'svg' : 'webgl'}
      data-reduced-motion={effectiveReducedMotion() ? 'true' : undefined}
    >
      <Show
        when={!useSvgFallback()}
        fallback={
          <CreoCharacterSvg
            persona={resolvedPersona()}
            characterType={resolvedType()}
            frame={fallbackFrame()}
            ariaLabel={props.ariaLabel ?? resolvedPersona().name}
          />
        }
      >
        <div
          ref={(el) => {
            tryMountWebgl(el)
          }}
          class="cu-char-webgl-host"
          role="img"
          aria-label={props.ariaLabel ?? resolvedPersona().name}
        />
      </Show>
    </div>
  )
}
