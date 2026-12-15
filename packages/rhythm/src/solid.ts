/**
 * rhythm/solid — SolidJS 向け単一 RAF 時計・単体 Presence 制御・Handoff 制御
 *
 * 画面内の UI (彗星 hairline・微脈動)、単体アクター (3D クレオくん召喚/退場)、
 * およびビュー切替ハンドオフ (<PresenceStage>) を 1 本の requestAnimationFrame ループで駆動し、
 * すべての要素が静止 (settled) し購読者が 0 の間は RAF を完全停止する。
 *
 * memory: mem_1Chxtv8zQD2dJtyPmQ5G8g / 移植予約: mem_1Chxvq4vBPGbtzYGYiyAx9
 */

import { type Accessor, createEffect, createSignal, onCleanup } from 'solid-js'
import { rhythmValue as editorValue } from './config'
import {
  createPresence,
  createPresenceHandoff,
  createPulseState,
  DEFAULT_CYCLE_BEATS,
  DEFAULT_ENTER_BEATS,
  DEFAULT_EXIT_BEATS,
  DEFAULT_HANDOFF_LEAD,
  isPresenceHandoffSettled,
  isPresenceSettled,
  type PresenceHandoffState,
  type PresenceState,
  type PulseState,
  requestPresenceEnter,
  requestPresenceExit,
  stepPresence,
  stepPresenceHandoff,
  stepPulseState,
  switchPresenceHandoff,
  triggerPulseClick,
} from './core'
import { DEFAULT_BPM as SCENE_BPM } from './tempo'

type FrameStepper = (dt: number, bpm: number, reduced: boolean) => void

const [sharedPulse, setSharedPulse] = createSignal<PulseState>(createPulseState())
let creoHovered = false
let pulseSubscribers = 0
const frameSteppers = new Set<FrameStepper>()
let rafId = 0
let lastTs = 0

function isReducedMotion(): boolean {
  if (typeof window === 'undefined') return false
  return Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
}

function hasActiveWork(): boolean {
  return pulseSubscribers > 0 || frameSteppers.size > 0
}

function ensureLoop(): void {
  if (typeof window === 'undefined') return
  if (!rafId && hasActiveWork()) {
    lastTs = 0
    rafId = requestAnimationFrame(tick)
  }
}

function stopLoopIfIdle(): void {
  if (!hasActiveWork() && rafId) {
    cancelAnimationFrame(rafId)
    rafId = 0
    lastTs = 0
  }
}

function tick(ts: number) {
  rafId = 0
  const dt = lastTs > 0 ? (ts - lastTs) / 1000 : 0.016
  lastTs = ts
  const bpm = editorValue('pulse.bpm', SCENE_BPM)
  const cycleBeats = editorValue('pulse.cycleBeats', DEFAULT_CYCLE_BEATS)
  const reduced = isReducedMotion()

  if (pulseSubscribers > 0 && !reduced) {
    setSharedPulse((prev) => stepPulseState(prev, { dt, hovered: creoHovered, bpm, cycleBeats }))
  }

  if (frameSteppers.size > 0) {
    // 追加分は次フレームへ回し、先行 callback が解除した購読は実行しない
    for (const stepper of [...frameSteppers]) {
      if (frameSteppers.has(stepper)) stepper(dt, bpm, reduced)
    }
  }

  if (hasActiveWork()) {
    if (!rafId) rafId = requestAnimationFrame(tick)
  } else {
    lastTs = 0
  }
}

function registerFrameStepper(stepper: FrameStepper): () => void {
  frameSteppers.add(stepper)
  ensureLoop()
  return () => {
    frameSteppers.delete(stepper)
    stopLoopIfIdle()
  }
}

// ═══════════════════════════════════════════════════════════════════════════
// Shared Field Pulse
// ═══════════════════════════════════════════════════════════════════════════

export function subscribeFieldPulse(): () => void {
  if (typeof window === 'undefined' || isReducedMotion()) return () => {}

  pulseSubscribers++
  ensureLoop()
  let released = false
  return () => {
    if (released) return
    released = true
    pulseSubscribers = Math.max(0, pulseSubscribers - 1)
    stopLoopIfIdle()
  }
}

export function setCreoPulseHover(hovered: boolean): void {
  creoHovered = hovered
}

export function pulseCreoClick(): void {
  setSharedPulse((prev) => triggerPulseClick(prev))
}

export { sharedPulse }

// ═══════════════════════════════════════════════════════════════════════════
// Layer 1 Solid Controller — 単体アクター入退場 (createPresenceController)
// ═══════════════════════════════════════════════════════════════════════════

export interface PresenceControllerOptions {
  initial?: 'gone' | 'dwelling' | 'entering'
  enterBeats?: () => number
  exitBeats?: () => number
}

export interface PresenceController {
  state: Accessor<PresenceState>
  summoned: Accessor<boolean>
  enter: (opts?: { fromZero?: boolean }) => void
  exit: () => void
  toggle: () => void
  dispose: () => void
}

export function createStandalonePresence(
  options: PresenceControllerOptions = {},
): PresenceController {
  const initialMode = options.initial ?? 'dwelling'
  const [state, setState] = createSignal<PresenceState>(createPresence(initialMode))
  let currentState = state()
  const updateState = (next: PresenceState) => {
    currentState = next
    setState(next)
  }
  const [summoned, setSummoned] = createSignal(initialMode !== 'gone')
  let currentSummoned = initialMode !== 'gone'
  let unregister: (() => void) | null = null

  const stopStepper = () => {
    if (unregister) {
      unregister()
      unregister = null
    }
  }

  const startStepperIfNeeded = () => {
    if (isPresenceSettled(currentState)) {
      stopStepper()
      return
    }
    if (isReducedMotion()) {
      updateState(stepPresence(currentState, { dt: 0, instant: true }))
      stopStepper()
      return
    }
    if (!unregister) {
      unregister = registerFrameStepper((dt, bpm, reduced) => {
        const enterBeats =
          options.enterBeats?.() ?? editorValue('presence.enterBeats', DEFAULT_ENTER_BEATS)
        const exitBeats =
          options.exitBeats?.() ?? editorValue('presence.exitBeats', DEFAULT_EXIT_BEATS)
        const next = stepPresence(currentState, {
          dt,
          bpm,
          enterBeats,
          exitBeats,
          instant: reduced,
        })
        updateState(next)
        if (isPresenceSettled(next)) {
          stopStepper()
        }
      })
    }
  }

  const enter = (opts?: { fromZero?: boolean }) => {
    currentSummoned = true
    setSummoned(true)
    updateState(opts?.fromZero ? createPresence('entering') : requestPresenceEnter(currentState))
    startStepperIfNeeded()
  }

  const exit = () => {
    currentSummoned = false
    setSummoned(false)
    updateState(requestPresenceExit(currentState))
    startStepperIfNeeded()
  }

  const toggle = () => {
    if (currentSummoned) {
      exit()
    } else {
      enter()
    }
  }

  if (!isPresenceSettled(currentState)) {
    startStepperIfNeeded()
  }

  return { state, summoned, enter, exit, toggle, dispose: stopStepper }
}

/** コンポーネントスコープ用: アンマウント時に自動で RAF 購読を解放 */
export function createPresenceController(
  options: PresenceControllerOptions = {},
): PresenceController {
  const ctrl = createStandalonePresence(options)
  onCleanup(ctrl.dispose)
  return ctrl
}

/**
 * 3D クレオくん用の共有単体 Presence コントローラ。
 * Three.js キャンバス初期化時・List⇄Structure 切替時・EditorPanel の召喚/退場テストから共通で操作できる。
 */
export const creoPresenceController = createStandalonePresence({ initial: 'dwelling' })
export const creoPresence = creoPresenceController.state
export const creoSummoned = creoPresenceController.summoned
export const summonCreo = creoPresenceController.enter
export const dismissCreo = creoPresenceController.exit
export const toggleCreoPresence = creoPresenceController.toggle

// ═══════════════════════════════════════════════════════════════════════════
// Layer 2 Solid Controller — タブ・ビュー切替の呼吸リレー (Handoff)
// ═══════════════════════════════════════════════════════════════════════════

export interface PresenceHandoffControllerOptions<K extends string = string> {
  initialPhase?: 'dwelling' | 'entering'
  enterBeats?: () => number
  exitBeats?: () => number
  lead?: () => number
  shouldImmediateEnter?: (prevKey: K, nextKey: K) => boolean
  onSettled?: () => void
}

export function createPresenceHandoffController<K extends string>(
  activeKey: Accessor<K>,
  options: PresenceHandoffControllerOptions<K> = {},
): Accessor<PresenceHandoffState<K>> {
  const [state, setState] = createSignal<PresenceHandoffState<K>>(
    createPresenceHandoff(activeKey(), options.initialPhase ?? 'dwelling'),
  )
  let currentState = state()
  let pendingSettlement = !isPresenceHandoffSettled(currentState)
  const updateState = (next: PresenceHandoffState<K>) => {
    currentState = next
    setState(next)
  }
  let unregister: (() => void) | null = null

  const stopStepper = () => {
    if (unregister) {
      unregister()
      unregister = null
    }
  }

  const settle = () => {
    stopStepper()
    if (pendingSettlement) {
      pendingSettlement = false
      options.onSettled?.()
    }
  }

  const startStepperIfNeeded = () => {
    if (isPresenceHandoffSettled(currentState)) {
      settle()
      return
    }
    if (isReducedMotion()) {
      updateState(stepPresenceHandoff(currentState, { dt: 0, instant: true }))
      settle()
      return
    }
    if (!unregister) {
      unregister = registerFrameStepper((dt, bpm, reduced) => {
        const enterBeats =
          options.enterBeats?.() ?? editorValue('presence.enterBeats', DEFAULT_ENTER_BEATS)
        const exitBeats =
          options.exitBeats?.() ?? editorValue('presence.exitBeats', DEFAULT_EXIT_BEATS)
        const lead = options.lead?.() ?? editorValue('presence.lead', DEFAULT_HANDOFF_LEAD)
        const next = stepPresenceHandoff(currentState, {
          dt,
          bpm,
          enterBeats,
          exitBeats,
          lead,
          instant: reduced,
        })
        updateState(next)
        if (isPresenceHandoffSettled(next)) {
          settle()
        }
      })
    }
  }

  createEffect(activeKey, (nextKey: K) => {
    if (nextKey !== currentState.activeKey) pendingSettlement = true
    const immediateEnter = options.shouldImmediateEnter?.(currentState.activeKey, nextKey) ?? false
    const switched = switchPresenceHandoff(currentState, nextKey, { immediateEnter })
    updateState(switched)
    startStepperIfNeeded()
  })

  if (!isPresenceHandoffSettled(currentState)) {
    startStepperIfNeeded()
  }

  onCleanup(stopStepper)

  return state
}
