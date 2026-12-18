// memory: mem_1Chxtv8zQD2dJtyPmQ5G8g
import { describe, expect, it } from 'bun:test'
import {
  cometTrail,
  computeStagedAnchorPoses,
  createPresence,
  createPresenceHandoff,
  createPulseState,
  DEFAULT_CYCLE_BEATS,
  DEFAULT_ENTER_BEATS,
  DEFAULT_EXIT_BEATS,
  DEFAULT_TRAVEL_BEATS,
  heartbeatEnvelope,
  isPresenceHandoffSettled,
  isPresenceSettled,
  requestPresenceEnter,
  requestPresenceExit,
  stepPresence,
  stepPresenceHandoff,
  stepPulseState,
  surroundEnterEnvelope,
  surroundStaggerEnvelope,
  switchPresenceHandoff,
  travelDurationMs,
  triggerPulseClick,
} from './core'

describe('heartbeatEnvelope', () => {
  it('周期境界 (0 と 1) で 0 に近く連続し、前半に鼓動のピークと休止区間を持つ', () => {
    expect(heartbeatEnvelope(0)).toBeLessThan(0.05)
    expect(heartbeatEnvelope(0.999)).toBeLessThan(0.05)

    // 主拍 ("ドク") と副拍 ("ン") の山があり、後半は静かな休止になる
    const primaryPeak = heartbeatEnvelope(0.1)
    const valley = heartbeatEnvelope(0.19)
    const secondaryPeak = heartbeatEnvelope(0.27)
    const rest = heartbeatEnvelope(0.75)

    expect(primaryPeak).toBeGreaterThan(0.8)
    expect(secondaryPeak).toBeGreaterThan(valley)
    expect(primaryPeak).toBeGreaterThan(secondaryPeak)
    expect(rest).toBeLessThan(0.02)
  })
})

describe('cometTrail', () => {
  it('先端位置で 1、後方テールで滑らかに減衰し、前方では 0 になる', () => {
    expect(cometTrail(0.5, 0.5, 0.2)).toBeCloseTo(1, 5)
    expect(cometTrail(0.5, 0.4, 0.2)).toBeCloseTo(0.25, 5)
    expect(cometTrail(0.5, 0.55, 0.2)).toBe(0)
    expect(cometTrail(0.5, 0.2, 0.2)).toBe(0)
  })
})

describe('stepPulseState', () => {
  it('平常時は共有クロックと同位相で静かに脈打ち、cometPhase と phase が同期する', () => {
    let s = createPulseState()
    s = stepPulseState(s, { dt: 0.5, hovered: false, bpm: 82.7 })
    expect(s.arousal).toBe(0)
    expect(s.cometPhase).toBeGreaterThan(0)
    expect(s.cometPhase).toBeLessThan(1)
    // 非ホバー時はキャラの鼓動位相と UI の cometPhase が一致して同調する
    expect(s.creoPhase).toBeCloseTo(s.cometPhase, 5)
  })

  it('ホバーで arousal が立ち上がり、ホバー解除時は立ち上がりよりゆっくり減衰する (非対称エンベロープ)', () => {
    let s = createPulseState()
    // 0.6秒ホバーで素早く反応する
    for (let i = 0; i < 60; i++) {
      s = stepPulseState(s, { dt: 0.01, hovered: true, bpm: 82.7 })
    }
    const peakArousal = s.arousal
    expect(peakArousal).toBeGreaterThan(0.55)

    // 同じ 0.6秒ホバーを外しても、深呼吸のように余韻が残る (減衰の方が緩やか)
    let released = s
    for (let i = 0; i < 60; i++) {
      released = stepPulseState(released, { dt: 0.01, hovered: false, bpm: 82.7 })
    }
    const dropAmount = peakArousal - released.arousal
    expect(dropAmount).toBeLessThan(peakArousal)
    expect(released.arousal).toBeGreaterThan(0.3)
  })

  it('ホバー切替の瞬間でも位相 (creoPhase) が不連続にジャンプしない', () => {
    let s = createPulseState()
    s = stepPulseState(s, { dt: 0.37, hovered: false, bpm: 82.7 })
    const before = s.creoPhase
    const after = stepPulseState(s, { dt: 0.016, hovered: true, bpm: 82.7 })
    const delta = (after.creoPhase - before + 1) % 1
    expect(delta).toBeGreaterThan(0)
    expect(delta).toBeLessThan(0.05)
  })

  it('クリックで clickImpulse が 1 になり、時間経過で指数減衰する', () => {
    let s = triggerPulseClick(createPulseState())
    expect(s.clickImpulse).toBe(1)
    for (let i = 0; i < 30; i++) {
      s = stepPulseState(s, { dt: 0.01, hovered: false, bpm: 82.7 })
    }
    expect(s.clickImpulse).toBeLessThan(0.7)
    expect(s.clickImpulse).toBeGreaterThan(0.1)
  })

  it('BPM (82.7) を変えずに周期拍数 (cycleBeats) を 2拍 → 10拍 (既定) に増やすと進行速度がちょうど 1/5 に落ちる', () => {
    const fast = stepPulseState(createPulseState(), {
      dt: 0.1,
      hovered: false,
      bpm: 82.7,
      cycleBeats: 2,
    })
    const calmDefault = stepPulseState(createPulseState(), {
      dt: 0.1,
      hovered: false,
      bpm: 82.7,
    })

    expect(DEFAULT_CYCLE_BEATS).toBe(10)
    expect(calmDefault.cometPhase).toBeCloseTo(fast.cometPhase / 5, 6)
    expect(calmDefault.creoPhase).toBeCloseTo(fast.creoPhase / 5, 6)
  })
})

describe('Presence (単体アクター入退場ステートマシン)', () => {
  it('gone から requestPresenceEnter で entering (0→1) を経て dwelling に到達し、requestPresenceExit で exiting (1→0) を経て gone に戻る', () => {
    let p = createPresence('gone')
    expect(p.phase).toBe('gone')
    expect(p.progress).toBe(0)
    expect(p.eased).toBe(0)
    expect(isPresenceSettled(p)).toBe(true)

    p = requestPresenceEnter(p)
    expect(p.phase).toBe('entering')
    expect(isPresenceSettled(p)).toBe(false)

    // BPM 60 (= 1拍 1.0s), enterBeats = 0.5 (= 0.5s で完了)
    for (let i = 0; i < 6; i++) {
      p = stepPresence(p, { dt: 0.05, bpm: 60, enterBeats: 0.5, exitBeats: 0.25 })
    }
    expect(p.phase).toBe('entering')
    expect(p.progress).toBeCloseTo(0.6, 5)
    expect(p.eased).toBeGreaterThan(0.6)

    for (let i = 0; i < 5; i++) {
      p = stepPresence(p, { dt: 0.05, bpm: 60, enterBeats: 0.5, exitBeats: 0.25 })
    }
    expect(p.phase).toBe('dwelling')
    expect(p.progress).toBe(1)
    expect(p.eased).toBe(1)
    expect(isPresenceSettled(p)).toBe(true)

    // 退場: exitBeats = 0.25 (= 0.25s で完了)
    p = requestPresenceExit(p)
    expect(p.phase).toBe('exiting')
    expect(p.progress).toBe(1)

    for (let i = 0; i < 3; i++) {
      p = stepPresence(p, { dt: 0.05, bpm: 60, enterBeats: 0.5, exitBeats: 0.25 })
    }
    expect(p.phase).toBe('exiting')
    expect(p.progress).toBeCloseTo(0.4, 5)

    for (let i = 0; i < 3; i++) {
      p = stepPresence(p, { dt: 0.05, bpm: 60, enterBeats: 0.5, exitBeats: 0.25 })
    }
    expect(p.phase).toBe('gone')
    expect(p.progress).toBe(0)
    expect(p.eased).toBe(0)
    expect(isPresenceSettled(p)).toBe(true)
  })

  it('入場途中の退場キャンセル・退場途中の再入場で progress と eased がジャンプせず現在値から連続反転する', () => {
    let p = createPresence('entering')
    for (let i = 0; i < 4; i++) {
      p = stepPresence(p, { dt: 0.05, bpm: 60, enterBeats: 0.5 })
    }
    const midProgress = p.progress
    const midEased = p.eased
    expect(midProgress).toBeGreaterThan(0.3)
    expect(midProgress).toBeLessThan(0.7)

    // 入場途中で退場へ反転: 同じ progress / eased から逆向きに降り始める
    const reversedToExit = requestPresenceExit(p)
    expect(reversedToExit.phase).toBe('exiting')
    expect(reversedToExit.progress).toBe(midProgress)
    expect(reversedToExit.eased).toBe(midEased)

    const steppedDown = stepPresence(reversedToExit, { dt: 0.02, bpm: 60, exitBeats: 0.5 })
    expect(steppedDown.progress).toBeLessThan(midProgress)
    expect(steppedDown.progress).toBeGreaterThan(0)

    // さらに退場途中で再召喚: 現在値から再び entering へ反転
    const reversedToEnter = requestPresenceEnter(steppedDown)
    expect(reversedToEnter.phase).toBe('entering')
    expect(reversedToEnter.progress).toBe(steppedDown.progress)
    expect(reversedToEnter.eased).toBe(steppedDown.eased)
  })

  it('BPM が速いほど拍長が短くなり、instant (reduced-motion) 指定時は 1 ステップで終端状態へスナップする', () => {
    const slow = stepPresence(createPresence('entering'), { dt: 0.05, bpm: 60, enterBeats: 1 })
    const fast = stepPresence(createPresence('entering'), { dt: 0.05, bpm: 120, enterBeats: 1 })
    expect(fast.progress).toBeCloseTo(slow.progress * 2, 5)

    const snappedIn = stepPresence(createPresence('entering'), { dt: 0.016, instant: true })
    expect(snappedIn.phase).toBe('dwelling')
    expect(snappedIn.progress).toBe(1)

    const snappedOut = stepPresence(requestPresenceExit(snappedIn), { dt: 0.016, instant: true })
    expect(snappedOut.phase).toBe('gone')
    expect(snappedOut.progress).toBe(0)
  })
})

describe('PresenceHandoff (タブ・ビュー切替の呼吸リレー)', () => {
  it('初期キーは dwelling で静止し、切替直後に旧スロットが exiting 開始・lead 消化後に新スロットが entering 重ね開始・旧スロット gone で破棄される', () => {
    let h = createPresenceHandoff('tab-a')
    expect(h.activeKey).toBe('tab-a')
    expect(h.slots).toHaveLength(1)
    expect(h.slots[0]?.presence.phase).toBe('dwelling')
    expect(isPresenceHandoffSettled(h)).toBe(true)

    // tab-a → tab-b へ切替: 即座に tab-a が exiting に入る
    h = switchPresenceHandoff(h, 'tab-b')
    expect(h.activeKey).toBe('tab-b')
    expect(isPresenceHandoffSettled(h)).toBe(false)
    expect(h.slots.find((s) => s.key === 'tab-a')?.presence.phase).toBe('exiting')

    // BPM 60 (= 1拍 1.0s), exitBeats = 0.4 (= 0.4s), enterBeats = 0.6 (= 0.6s), lead = 0.5
    // 0.1s 経過時点 (退場 25% < lead 50%): まだ tab-a 単独で息を吐いている
    h = stepPresenceHandoff(h, {
      dt: 0.1,
      bpm: 60,
      exitBeats: 0.4,
      enterBeats: 0.6,
      lead: 0.5,
    })
    expect(h.slots.map((s) => s.key)).toEqual(['tab-a'])
    expect(h.slots[0]?.presence.progress).toBeCloseTo(0.75, 5)

    // さらに 0.15s (= 計 0.25s、退場 62.5% >= lead 50%): tab-a の余韻に重なって tab-b が entering で立ち上がる
    h = stepPresenceHandoff(h, {
      dt: 0.1,
      bpm: 60,
      exitBeats: 0.4,
      enterBeats: 0.6,
      lead: 0.5,
    })
    h = stepPresenceHandoff(h, {
      dt: 0.05,
      bpm: 60,
      exitBeats: 0.4,
      enterBeats: 0.6,
      lead: 0.5,
    })
    expect(h.slots.map((s) => s.key)).toEqual(['tab-a', 'tab-b'])
    const slotA = h.slots.find((s) => s.key === 'tab-a')!
    const slotB = h.slots.find((s) => s.key === 'tab-b')!
    expect(slotA.presence.phase).toBe('exiting')
    expect(slotB.presence.phase).toBe('entering')
    expect(slotB.presence.progress).toBeGreaterThan(0)

    // 残りを進めると tab-a は gone 到達と同時に破棄され、tab-b 単独の dwelling に収束する
    for (let i = 0; i < 15; i++) {
      h = stepPresenceHandoff(h, {
        dt: 0.05,
        bpm: 60,
        exitBeats: 0.4,
        enterBeats: 0.6,
        lead: 0.5,
      })
    }
    expect(h.slots.map((s) => s.key)).toEqual(['tab-b'])
    expect(h.slots[0]?.presence.phase).toBe('dwelling')
    expect(isPresenceHandoffSettled(h)).toBe(true)
  })

  it('退場途中で元のタブへ戻したとき、アンマウントせず現在の progress から滑らかに dwelling へ復帰する', () => {
    let h = createPresenceHandoff('tab-a')
    h = switchPresenceHandoff(h, 'tab-b')
    // tab-a が退場し、tab-b も重なり始めた途中状態を作る
    for (let i = 0; i < 5; i++) {
      h = stepPresenceHandoff(h, {
        dt: 0.05,
        bpm: 60,
        exitBeats: 0.4,
        enterBeats: 0.6,
        lead: 0.5,
      })
    }
    const progressABefore = h.slots.find((s) => s.key === 'tab-a')!.presence.progress
    const progressBBefore = h.slots.find((s) => s.key === 'tab-b')!.presence.progress
    expect(progressABefore).toBeGreaterThan(0)
    expect(progressBBefore).toBeGreaterThan(0)

    // 途中で tab-a に戻す: 両方ジャンプせず反転
    h = switchPresenceHandoff(h, 'tab-a')
    const slotAAfter = h.slots.find((s) => s.key === 'tab-a')!
    const slotBAfter = h.slots.find((s) => s.key === 'tab-b')!
    expect(slotAAfter.presence.phase).toBe('entering')
    expect(slotAAfter.presence.progress).toBe(progressABefore)
    expect(slotBAfter.presence.phase).toBe('exiting')
    expect(slotBAfter.presence.progress).toBe(progressBBefore)

    for (let i = 0; i < 15; i++) {
      h = stepPresenceHandoff(h, {
        dt: 0.05,
        bpm: 60,
        exitBeats: 0.4,
        enterBeats: 0.6,
        lead: 0.5,
      })
    }
    expect(h.slots.map((s) => s.key)).toEqual(['tab-a'])
    expect(isPresenceHandoffSettled(h)).toBe(true)
  })

  it('高速な 3 連続タブ切替 (A → B → C) でも孤児スロットを残さず最終的に C 単独の dwelling へ収束する', () => {
    let h = createPresenceHandoff('tab-a')
    h = switchPresenceHandoff(h, 'tab-b')
    h = stepPresenceHandoff(h, { dt: 0.1, bpm: 60, exitBeats: 0.3, enterBeats: 0.5, lead: 0.5 })
    // B が入場途中でさらに C へ切替
    h = stepPresenceHandoff(h, { dt: 0.1, bpm: 60, exitBeats: 0.3, enterBeats: 0.5, lead: 0.5 })
    h = switchPresenceHandoff(h, 'tab-c')

    for (let i = 0; i < 20; i++) {
      h = stepPresenceHandoff(h, { dt: 0.05, bpm: 60, exitBeats: 0.3, enterBeats: 0.5, lead: 0.5 })
    }
    expect(h.slots.map((s) => s.key)).toEqual(['tab-c'])
    expect(h.slots[0]?.presence.phase).toBe('dwelling')
    expect(isPresenceHandoffSettled(h)).toBe(true)
  })

  it('immediateEnter 指定時 (共有 Anchor 遷移) は切替と同時に新スロットが entering (progress=0) でマウントされ、1フレームの空白も作らない', () => {
    let h = createPresenceHandoff('/')
    h = switchPresenceHandoff(h, '/projects/creo-memories', { immediateEnter: true })

    expect(h.slots.map((s) => s.key)).toEqual(['/', '/projects/creo-memories'])
    expect(h.slots[0]?.presence.phase).toBe('exiting')
    expect(h.slots[1]?.presence.phase).toBe('entering')
    expect(h.slots[1]?.presence.progress).toBe(0)
  })
})

describe('Anchor 連携ヘルパー (surroundEnterEnvelope & travelDurationMs)', () => {
  it('surroundEnterEnvelope は前半の退場リード区間で 0 を保ち、後半で滑らかに 1 へ立ち上がる', () => {
    // lead = 0.6 のとき、前半の待機区間 (progress <= 0.33 付近) は 0 のまま舞台を空ける
    expect(surroundEnterEnvelope(0, 0.6)).toBe(0)
    expect(surroundEnterEnvelope(0.25, 0.6)).toBe(0)

    const mid = surroundEnterEnvelope(0.65, 0.6)
    expect(mid).toBeGreaterThan(0.2)
    expect(mid).toBeLessThan(0.8)

    expect(surroundEnterEnvelope(1, 0.6)).toBe(1)
  })

  it('travelDurationMs は共有 BPM と拍数から FLIP 移動時間 (ms) を算出する', () => {
    // 60 BPM (= 1拍 1000ms) × 0.75 拍 = 750ms
    expect(travelDurationMs(60, 0.75)).toBe(750)
    // 120 BPM (= 1拍 500ms) × 0.8 拍 = 400ms
    expect(travelDurationMs(120, 0.8)).toBe(400)
    // 既定拍数は BPM 82.7 を保ったまま従来の約 5 倍のゆったりした周期を持つ
    expect(DEFAULT_TRAVEL_BEATS).toBeCloseTo(4.75, 5)
    expect(DEFAULT_ENTER_BEATS).toBeCloseTo(3.25, 5)
    expect(DEFAULT_EXIT_BEATS).toBeCloseTo(2.1, 5)
    expect(travelDurationMs(82.7)).toBeGreaterThan(3400)
    expect(travelDurationMs(82.7)).toBeLessThan(3500)
  })

  it('computeStagedAnchorPoses (to-detail) は斜め直行せず、第1段で高さを保ったまま真横(右)へ移動し、第2段で主役席の高さとサイズへ展開する', () => {
    const poses = computeStagedAnchorPoses({
      from: { left: 300, top: 340, width: 110, height: 20 },
      to: { left: 460, top: 140, width: 242, height: 44 },
      direction: 'to-detail',
    })

    expect(poses).toHaveLength(3)
    const [start, mid, end] = poses
    // 第1段 (start -> mid): Y と scale は変化せず、X だけが右へ進む
    expect(mid!.x).toBeGreaterThan(start!.x)
    expect(mid!.y).toBeCloseTo(start!.y, 5)
    expect(mid!.scale).toBeCloseTo(start!.scale, 5)

    // 第2段 (mid -> end): 主役席 (0, 0, scale=1) へレイアウト収束する
    expect(end).toEqual({ offset: 1, x: 0, y: 0, scale: 1 })
  })

  it('computeStagedAnchorPoses (to-list) は第1段で右列のまま行の高さ・サイズへ畳まれ、第2段で真横(左)の元の列へ合流する', () => {
    const poses = computeStagedAnchorPoses({
      from: { left: 460, top: 140, width: 242, height: 44 },
      to: { left: 300, top: 340, width: 110, height: 20 },
      direction: 'to-list',
    })

    expect(poses).toHaveLength(3)
    const [start, mid, end] = poses
    // 第1段: X は右ステージ列のまま、Y が 0 (行の高さ) かつ scale が 1 (行のサイズ) になる
    expect(mid!.x).toBeCloseTo(start!.x, 5)
    expect(mid!.y).toBe(0)
    expect(mid!.scale).toBe(1)
    // 第2段: 真横 (左) に滑って (0, 0, 1) に着地
    expect(start!.x).toBeGreaterThan(0)
    expect(end).toEqual({ offset: 1, x: 0, y: 0, scale: 1 })
  })

  it('surroundStaggerEnvelope は第1段の分離中は 0 で待機し、第2段で staggerIndex 順に上からレイアウト展開する', () => {
    expect(surroundStaggerEnvelope(0.35, 0.55, 0)).toBe(0)
    expect(surroundStaggerEnvelope(0.35, 0.55, 2)).toBe(0)

    // 第2段の途中 (progress = 0.7): 上段 (index 0) の方が下段 (index 2) より先に立ち上がる
    const head = surroundStaggerEnvelope(0.7, 0.55, 0)
    const body = surroundStaggerEnvelope(0.7, 0.55, 2)
    expect(head).toBeGreaterThan(body)
    expect(body).toBeGreaterThan(0)

    expect(surroundStaggerEnvelope(1, 0.55, 3)).toBe(1)
  })
})
