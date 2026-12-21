import type { CreoTemperament } from './persona'

export type AttentionMode = 'idle' | 'notice' | 'greet' | 'shy'

export interface PointerSample {
  /** ポインタがステージ領域内にあるか */
  inside: boolean
  /** 中心基準の正規化座標 [-1, 1] (右が +x、上が +y) */
  x: number
  y: number
  /** このフレームでクリック/タップされたか */
  clicked?: boolean
  /** 背面タブから復帰した瞬間か */
  tabReturned?: boolean
}

export interface AttentionState {
  mode: AttentionMode
  modeTimer: number
  idleTimer: number
  gazeX: number
  gazeY: number
  headYaw: number
  headPitch: number
}

export function createAttentionState(): AttentionState {
  return {
    mode: 'idle',
    modeTimer: 0,
    idleTimer: 0,
    gazeX: 0,
    gazeY: 0,
    headYaw: 0,
    headPitch: 0,
  }
}

function approach(current: number, target: number, tauSec: number, dt: number): number {
  const alpha = 1 - Math.exp(-dt / Math.max(0.01, tauSec))
  return current + (target - current) * alpha
}

export function stepAttention(
  state: AttentionState,
  dt: number,
  temperament: CreoTemperament,
  pointer: PointerSample,
): AttentionState {
  const safeDt = Number.isFinite(dt) && dt > 0 ? Math.min(dt, 1) : 0
  const px = Number.isFinite(pointer.x) ? Math.max(-1, Math.min(1, pointer.x)) : 0
  const py = Number.isFinite(pointer.y) ? Math.max(-1, Math.min(1, pointer.y)) : 0
  const dist = Math.hypot(px, py)

  let nextMode: AttentionMode = state.mode
  let modeTimer = Math.max(0, state.modeTimer - safeDt)
  let idleTimer = pointer.inside ? 0 : state.idleTimer + safeDt

  const shyThreshold = 0.45 // なつきがこの値未満だとクリックや至近距離で照れやすい
  const greetDist = 0.35 + temperament.natsuki * 0.35

  if (pointer.clicked) {
    nextMode = temperament.natsuki < shyThreshold ? 'shy' : 'greet'
    modeTimer = 1.4
    idleTimer = 0
  } else if (pointer.tabReturned) {
    nextMode = 'greet'
    modeTimer = 1.1
    idleTimer = 0
  } else if (modeTimer <= 0) {
    if (!pointer.inside) {
      nextMode = idleTimer > 0.6 ? 'idle' : state.mode
    } else if (dist <= greetDist) {
      nextMode = temperament.natsuki < 0.25 && dist < 0.2 ? 'shy' : 'greet'
    } else {
      nextMode = 'notice'
    }
  }

  if (!pointer.inside && idleTimer > 1.2) {
    nextMode = 'idle'
    modeTimer = 0
  }

  // 視線・顔の向き: 控えめでしつこくない量 (spec 原則 4)、応答は ~0.25-0.3s (design §2)
  const reach = 0.55 + temperament.natsuki * 0.45
  let targetGazeX = 0
  let targetGazeY = 0
  let targetYaw = 0
  let targetPitch = 0

  if (nextMode === 'notice' || nextMode === 'greet') {
    const gazeScale = nextMode === 'greet' ? 0.055 : 0.04
    const headScale = nextMode === 'greet' ? 0.22 : 0.1
    targetGazeX = px * gazeScale * reach
    targetGazeY = py * gazeScale * 0.8 * reach
    targetYaw = px * headScale * reach
    targetPitch = -py * headScale * 0.6 * reach
  } else if (nextMode === 'shy') {
    // 照れ = 少しだけ視線と顔を斜め下へ逸らす
    const awaySign = px >= 0 ? -1 : 1
    targetGazeX = awaySign * 0.035
    targetGazeY = -0.025
    targetYaw = awaySign * 0.12
    targetPitch = 0.08
  }

  return {
    mode: nextMode,
    modeTimer,
    idleTimer,
    gazeX: approach(state.gazeX, targetGazeX, 0.18, safeDt),
    gazeY: approach(state.gazeY, targetGazeY, 0.18, safeDt),
    headYaw: approach(state.headYaw, targetYaw, 0.28, safeDt),
    headPitch: approach(state.headPitch, targetPitch, 0.28, safeDt),
  }
}
