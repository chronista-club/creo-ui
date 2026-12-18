/**
 * rhythm/core — 画面全体の「集中を促す微脈動」純粋状態機械・波形プリミティブ
 *
 * 実験場 (`anycreative.tech`) で実画面と EditorPanel から温度感・API を揉み、
 * 固まった段階でそのまま `creo-ui/packages/rhythm` (`@chronista-club/creo-ui-rhythm`) へ 1:1 移植する単一正本。
 * memory: mem_1Chxtv8zQD2dJtyPmQ5G8g / 移植予約: mem_1Chxvq4vBPGbtzYGYiyAx9
 */

import { DEFAULT_BPM as SCENE_BPM } from './tempo'

export interface PulseState {
  /** UI 全体 (彗星粒子・hairline 微光) の共有位相 [0, 1) */
  cometPhase: number
  /** クレオくん固有の鼓動位相 [0, 1) — 非ホバー時は cometPhase に滑らかに位相ロック */
  creoPhase: number
  /** ホバー活性度 [0, 1] (attack 速・release 緩の非対称エンベロープ) */
  arousal: number
  /** クリック時の単発インパルス [0, 1] */
  clickImpulse: number
  /** 現在のクレオくん鼓動強度 [0, 1+] */
  creoBeat: number
  /** 現在の UI 共有呼吸強度 [0, 1] */
  uiBeat: number
}

export interface StepPulseInput {
  dt: number
  hovered: boolean
  bpm?: number
  /** 1 サイクルに要する拍数 (BPM は変えず周期を増減する。既定 10 拍 ≈ 7.26s @ 82.7 BPM) */
  cycleBeats?: number
}

export const DEFAULT_CYCLE_BEATS = 10

const ATTACK_TAU = 0.55 // ホバー開始: すっと気づく
const RELEASE_TAU = 1.75 // ホバー解除: 深呼吸のようにゆっくり静まる
const CLICK_TAU = 0.42 // クリック応答の余韻

/**
 * 有機的な二拍子心拍波形 ("ドク・ン…")。
 * phase ∈ [0, 1) に対し、周期境界 (0 と 1) で滑らかに 0 へ収束する。
 */
export function heartbeatEnvelope(phase: number): number {
  const p = ((phase % 1) + 1) % 1
  const d1 = (p - 0.1) / 0.045
  const d2 = (p - 0.27) / 0.052
  const primary = Math.exp(-0.5 * d1 * d1)
  const secondary = 0.52 * Math.exp(-0.5 * d2 * d2)
  const edge = Math.min(1, p / 0.03) * Math.min(1, (1 - p) / 0.05)
  return (primary + secondary) * edge
}

/**
 * hairline / statusline 上の彗星粒子の輝度 (0..1)。
 * phase = 彗星先端の現在位置 [0, 1)、position = サンプル座標 [0, 1]。
 * 先端でもっとも明るく、後方 tailLength 区間に滑らかな残光を残す。
 */
export function cometTrail(phase: number, position: number, tailLength = 0.14): number {
  if (tailLength <= 0) return 0
  const head = ((phase % 1) + 1) % 1
  const dist = head - position
  if (dist < 0 || dist > tailLength) return 0
  const t = 1 - dist / tailLength
  return t * t
}

export function createPulseState(): PulseState {
  return {
    cometPhase: 0,
    creoPhase: 0,
    arousal: 0,
    clickImpulse: 0,
    creoBeat: 0,
    uiBeat: 0,
  }
}

export function triggerPulseClick(state: PulseState): PulseState {
  return {
    ...state,
    clickImpulse: 1,
    creoBeat: Math.max(state.creoBeat, 1),
  }
}

function wrapPhase(p: number): number {
  return ((p % 1) + 1) % 1
}

function shortestPhaseDiff(target: number, current: number): number {
  let d = wrapPhase(target - current)
  if (d > 0.5) d -= 1
  return d
}

export function stepPulseState(state: PulseState, input: StepPulseInput): PulseState {
  const dt = Math.max(0, Math.min(input.dt, 0.1))
  const bpm = input.bpm ?? SCENE_BPM
  const cycleBeats = Math.max(0.25, input.cycleBeats ?? DEFAULT_CYCLE_BEATS)

  // BPM (82.7) は固定したまま、周期拍数 (既定 10 拍 ≈ 7.26 秒 / 1 サイクル) で穏やかな呼吸速度をつくる
  const baseHz = bpm / (60 * cycleBeats)

  const targetArousal = input.hovered ? 1 : 0
  const tau = input.hovered ? ATTACK_TAU : RELEASE_TAU
  const alpha = 1 - Math.exp(-dt / tau)
  const nextArousal = state.arousal + (targetArousal - state.arousal) * alpha
  const arousal = nextArousal < 0.0005 && !input.hovered ? 0 : nextArousal

  const cometPhase = wrapPhase(state.cometPhase + dt * baseHz)

  const creoHz = baseHz * (1 + arousal * 0.85)
  let creoPhase = wrapPhase(state.creoPhase + dt * creoHz)

  // 非ホバーで落ち着いてきたら、位相を飛ばさず UI の共有拍 (cometPhase) へそっと引き込む
  if (!input.hovered && arousal < 0.25) {
    const pull = (1 - arousal / 0.25) * Math.min(1, dt * 1.8)
    creoPhase = wrapPhase(creoPhase + shortestPhaseDiff(cometPhase, creoPhase) * pull)
  }

  const clickImpulse =
    state.clickImpulse > 0.001 ? state.clickImpulse * Math.exp(-dt / CLICK_TAU) : 0

  const uiBeat = heartbeatEnvelope(cometPhase)
  const creoBeat = Math.min(
    1.35,
    heartbeatEnvelope(creoPhase) * (1 + arousal * 0.45) + clickImpulse * 0.75,
  )

  return {
    cometPhase,
    creoPhase,
    arousal,
    clickImpulse,
    creoBeat,
    uiBeat,
  }
}

// ═══════════════════════════════════════════════════════════════════════════
// Layer 1: Presence — 単体アクター制御 (entering → dwelling → exiting → gone)
// ═══════════════════════════════════════════════════════════════════════════

export type PresencePhase = 'entering' | 'dwelling' | 'exiting' | 'gone'

export interface PresenceState {
  phase: PresencePhase
  /** 線形正規化進行度 [0, 1] (0 = gone, 1 = dwelling)。途中反転時も値を維持 */
  progress: number
  /** 描画用の滑らかなイージング進行度 [0, 1] (C¹ 連続・反転時もジャンプなし) */
  eased: number
}

export interface StepPresenceInput {
  dt: number
  bpm?: number
  /** 入場に要する拍数 (1拍 = 60 / bpm 秒)。既定 3.25 拍 (≈2.36s @ 82.7 BPM) */
  enterBeats?: number
  /** 退場に要する拍数 (1拍 = 60 / bpm 秒)。既定 2.10 拍 (≈1.52s @ 82.7 BPM) */
  exitBeats?: number
  /** prefers-reduced-motion 等で即時終端へスナップさせる場合 true */
  instant?: boolean
}

export const DEFAULT_ENTER_BEATS = 3.25
export const DEFAULT_EXIT_BEATS = 2.1
export const DEFAULT_HANDOFF_LEAD = 0.55
export const DEFAULT_TRAVEL_BEATS = 4.75

/** [0, 1] 上の単調 C¹ smoothstep (p と 1 対 1 対応し、途中反転してもジャンプしない) */
export function smoothPresence(progress: number): number {
  const p = Math.max(0, Math.min(1, progress))
  return p * p * (3 - 2 * p)
}

export function createPresence(
  initial: 'gone' | 'dwelling' | 'entering' = 'dwelling',
): PresenceState {
  if (initial === 'dwelling') {
    return { phase: 'dwelling', progress: 1, eased: 1 }
  }
  if (initial === 'entering') {
    return { phase: 'entering', progress: 0, eased: 0 }
  }
  return { phase: 'gone', progress: 0, eased: 0 }
}

export function isPresenceSettled(state: PresenceState): boolean {
  return state.phase === 'dwelling' || state.phase === 'gone'
}

export function requestPresenceEnter(state: PresenceState): PresenceState {
  if (state.phase === 'dwelling' || state.progress >= 1) {
    return { phase: 'dwelling', progress: 1, eased: 1 }
  }
  if (state.phase === 'entering') return state
  return {
    phase: 'entering',
    progress: state.progress,
    eased: smoothPresence(state.progress),
  }
}

export function requestPresenceExit(state: PresenceState): PresenceState {
  if (state.phase === 'gone' || state.progress <= 0) {
    return { phase: 'gone', progress: 0, eased: 0 }
  }
  if (state.phase === 'exiting') return state
  return {
    phase: 'exiting',
    progress: state.progress,
    eased: smoothPresence(state.progress),
  }
}

export function stepPresence(state: PresenceState, input: StepPresenceInput): PresenceState {
  if (state.phase === 'dwelling' || state.phase === 'gone') {
    return state
  }

  if (input.instant) {
    return state.phase === 'entering'
      ? { phase: 'dwelling', progress: 1, eased: 1 }
      : { phase: 'gone', progress: 0, eased: 0 }
  }

  const dt = Math.max(0, Math.min(input.dt, 0.1))
  const bpm = Math.max(10, input.bpm ?? SCENE_BPM)
  const beatSec = 60 / bpm

  if (state.phase === 'entering') {
    const dur = Math.max(0.01, (input.enterBeats ?? DEFAULT_ENTER_BEATS) * beatSec)
    const next = state.progress + dt / dur
    if (next >= 1) {
      return { phase: 'dwelling', progress: 1, eased: 1 }
    }
    return { phase: 'entering', progress: next, eased: smoothPresence(next) }
  }

  // exiting
  const dur = Math.max(0.01, (input.exitBeats ?? DEFAULT_EXIT_BEATS) * beatSec)
  const next = state.progress - dt / dur
  if (next <= 0) {
    return { phase: 'gone', progress: 0, eased: 0 }
  }
  return { phase: 'exiting', progress: next, eased: smoothPresence(next) }
}

// ═══════════════════════════════════════════════════════════════════════════
// Layer 2: PresenceHandoff — タブ・ビュー切替の呼吸リレー調停
// ═══════════════════════════════════════════════════════════════════════════

export interface HandoffSlot<K extends string = string> {
  key: K
  presence: PresenceState
}

export interface PresenceHandoffState<K extends string = string> {
  activeKey: K
  slots: readonly HandoffSlot<K>[]
}

export interface StepPresenceHandoffInput extends StepPresenceInput {
  /**
   * 前のビューが退場をどれだけ進めてから次のビューが入場を始めるか [0, 1]。
   * - 0.00 = 同時クロスフェード
   * - 0.55 = 呼吸のリレー (既定: 退場が先行し、後半の余韻に重なって次が入場)
   * - 1.00 = 完全順次 (前のビューが gone になってから次が入場)
   */
  lead?: number
}

export function createPresenceHandoff<K extends string = string>(
  initialKey: NoInfer<K>,
  initialPhase: 'dwelling' | 'entering' = 'dwelling',
): PresenceHandoffState<K> {
  return {
    activeKey: initialKey,
    slots: [{ key: initialKey, presence: createPresence(initialPhase) }],
  }
}

export function isPresenceHandoffSettled<K extends string>(
  state: PresenceHandoffState<K>,
): boolean {
  return (
    state.slots.length === 1 &&
    state.slots[0]?.key === state.activeKey &&
    state.slots[0]?.presence.phase === 'dwelling'
  )
}

export interface SwitchPresenceHandoffOptions {
  /**
   * 共有 Anchor (FLIP で旅する Entity) がある場合 true。
   * 切替と同時に新スロットを `entering` (progress=0) でマウントし、1 フレームの空白も作らずバトンを渡す。
   */
  immediateEnter?: boolean
}

export function switchPresenceHandoff<K extends string>(
  state: PresenceHandoffState<K>,
  nextKey: K,
  options: SwitchPresenceHandoffOptions = {},
): PresenceHandoffState<K> {
  if (nextKey === state.activeKey && isPresenceHandoffSettled(state)) {
    return state
  }

  let foundNext = false
  const nextSlots: HandoffSlot<K>[] = []
  for (const slot of state.slots) {
    if (slot.key === nextKey) {
      foundNext = true
      nextSlots.push({ key: slot.key, presence: requestPresenceEnter(slot.presence) })
    } else {
      const exiting = requestPresenceExit(slot.presence)
      if (exiting.phase !== 'gone') {
        nextSlots.push({ key: slot.key, presence: exiting })
      }
    }
  }

  if (!foundNext && options.immediateEnter) {
    nextSlots.push({ key: nextKey, presence: createPresence('entering') })
  }

  return {
    activeKey: nextKey,
    slots: nextSlots,
  }
}

export function stepPresenceHandoff<K extends string>(
  state: PresenceHandoffState<K>,
  input: StepPresenceHandoffInput,
): PresenceHandoffState<K> {
  if (isPresenceHandoffSettled(state)) {
    return state
  }

  if (input.instant) {
    return {
      activeKey: state.activeKey,
      slots: [{ key: state.activeKey, presence: createPresence('dwelling') }],
    }
  }

  const lead = Math.max(0, Math.min(1, input.lead ?? DEFAULT_HANDOFF_LEAD))
  const threshold = 1 - lead

  let prevOutgoingMax = 0
  let hasActiveSlot = false
  for (const slot of state.slots) {
    if (slot.key === state.activeKey) {
      hasActiveSlot = true
    } else if (slot.presence.progress > prevOutgoingMax) {
      prevOutgoingMax = slot.presence.progress
    }
  }

  let nextOutgoingMax = 0
  const nextSlots: HandoffSlot<K>[] = []

  for (const slot of state.slots) {
    if (slot.key === state.activeKey) {
      nextSlots.push({
        key: slot.key,
        presence: stepPresence(requestPresenceEnter(slot.presence), input),
      })
    } else {
      const stepped = stepPresence(requestPresenceExit(slot.presence), input)
      if (stepped.progress > nextOutgoingMax) {
        nextOutgoingMax = stepped.progress
      }
      if (stepped.phase !== 'gone') {
        nextSlots.push({ key: slot.key, presence: stepped })
      }
    }
  }

  if (!hasActiveSlot && nextOutgoingMax <= threshold) {
    const clampedDt = Math.max(0, Math.min(input.dt, 0.1))
    let spawnDt = clampedDt
    if (prevOutgoingMax > threshold) {
      const denom = prevOutgoingMax - nextOutgoingMax
      spawnDt = denom > 0 ? clampedDt * ((threshold - nextOutgoingMax) / denom) : 0
    }
    const spawned =
      spawnDt > 0
        ? stepPresence(createPresence('entering'), { ...input, dt: spawnDt })
        : createPresence('entering')
    nextSlots.push({ key: state.activeKey, presence: spawned })
  }

  return {
    activeKey: state.activeKey,
    slots: nextSlots,
  }
}

// ═══════════════════════════════════════════════════════════════════════════
// Layer 3: Anchor × Presence 統合プリミティブ (Exit × FLIP Anchor × Enter)
// ═══════════════════════════════════════════════════════════════════════════

/**
 * 共有 Anchor (アイコン + 名前) が即時移動する間、周囲の脇役要素が「退場の余韻を待ってから
 * ふわっと現れる」ための遅延イージング曲線 [0, 1]。
 */
export function surroundEnterEnvelope(
  progress: number,
  lead: number = DEFAULT_HANDOFF_LEAD,
): number {
  const p = Math.max(0, Math.min(1, progress))
  if (p >= 1) return 1
  const clampedLead = Math.max(0, Math.min(0.95, lead))
  const delay = clampedLead > 0 ? Math.max(0.36, clampedLead * 0.72) : 0
  if (p <= delay) return 0
  return smoothPresence((p - delay) / (1 - delay))
}

/** 共有 BPM と移動拍数から creo-ui-frame の FLIP duration (ms) を算出する */
export function travelDurationMs(
  bpm: number = SCENE_BPM,
  travelBeats: number = DEFAULT_TRAVEL_BEATS,
): number {
  const safeBpm = Math.max(10, bpm)
  const safeBeats = Math.max(0.05, travelBeats)
  return Math.round((60 / safeBpm) * safeBeats * 1000)
}

export interface AnchorBox {
  left: number
  top: number
  width: number
  height: number
}

export interface StagedAnchorPose {
  offset: number
  x: number
  y: number
  scale: number
}

export interface StagedAnchorInput {
  from: AnchorBox
  to: AnchorBox
  direction: 'to-detail' | 'to-list'
  /** アイコンと名前を第1段で剛体一体として横移動させるための共有ステップ幅 (px) */
  sharedStepX?: number
}

/**
 * 2点間を斜めに直行せず、
 * - `to-detail`: ① 高さとサイズを保ったまま真横(右)へ分離ステップ → ② 主役席の高さとサイズへレイアウト展開
 * - `to-list`  : ① 右ステージ列のまま対象行の高さとサイズへ畳む → ② 真横(左)の元の列へ合流
 * の 2 段階キーフレーム (`transform-origin: 0% 50%` 基準) を純粋計算する。
 */
export function computeStagedAnchorPoses(input: StagedAnchorInput): readonly StagedAnchorPose[] {
  const { from, to, direction } = input
  const fromCy = from.top + from.height / 2
  const toCy = to.top + to.height / 2
  const dx = from.left - to.left
  const dy = fromCy - toCy

  const fromArea = from.width * from.height
  const toArea = to.width * to.height
  const scale0 = toArea > 0 && fromArea > 0 ? Math.sqrt(fromArea / toArea) : 1

  if (direction === 'to-detail') {
    const stepRightPx = input.sharedStepX ?? Math.max(48, to.left - from.left)
    return [
      { offset: 0, x: dx, y: dy, scale: scale0 },
      { offset: 0.42, x: dx + stepRightPx, y: dy, scale: scale0 },
      { offset: 1, x: 0, y: 0, scale: 1 },
    ]
  }

  const holdRightPx = input.sharedStepX ?? Math.max(48, from.left - to.left)
  return [
    { offset: 0, x: dx, y: dy, scale: scale0 },
    { offset: 0.46, x: holdRightPx, y: 0, scale: 1 },
    { offset: 1, x: 0, y: 0, scale: 1 },
  ]
}

/**
 * 第1段 (分離フェーズ) の間は 0 で待機し、第2段 (レイアウトフェーズ) で
 * `staggerIndex` (0 = ヘッダ周囲, 1 = 左ガター, 2 = 概要, 3 = 年表…) の順に上から組み上げる曲線 [0, 1]。
 */
export function surroundStaggerEnvelope(
  progress: number,
  lead: number = DEFAULT_HANDOFF_LEAD,
  staggerIndex: number = 0,
): number {
  const p = Math.max(0, Math.min(1, progress))
  if (p >= 1) return 1
  const clampedLead = Math.max(0, Math.min(0.95, lead))
  const baseDelay = clampedLead > 0 ? Math.max(0.4, Math.min(0.76, clampedLead * 0.76)) : 0
  const idx = Math.max(0, Math.min(6, staggerIndex))
  const delay = Math.min(0.88, baseDelay + idx * 0.065)
  if (p <= delay) return 0
  return smoothPresence((p - delay) / (1 - delay))
}
