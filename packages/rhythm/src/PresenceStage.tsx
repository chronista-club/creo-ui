/**
 * PresenceStage — タブ・ルート等のビュー切替を「呼吸のリレー」および
 * `Exit × Anchor (FLIP) × Enter` の 3 役で受け渡すコンテナ
 *
 * - 単一セルの CSS Grid (`grid-area: 1 / 1`) で退場スロットと入場スロットを同一座標に重ねる。
 * - `enableRouteAnchor` 有効時、アプリが `matchRoute` で解決した共有 Entity (アイコン + 名前) を持つ
 *   着地スロットをフレーム空白なしでマウントし、外枠は透明化せず周囲要素だけを `surroundStyle()` で遅延入場させる。
 * - `preserveScrollOnExit` 有効時は、ルート遷移による `window.scrollY` 変化を退場スロット側で打ち消し、
 *   スクロール途中のリストから押したときも非選択行が画面ジャンプせずその場で静かに退場する。
 *
 * memory: mem_1Chxtv8zQD2dJtyPmQ5G8g / 移植予約: mem_1Chxvq4vBPGbtzYGYiyAx9
 */

import type { JSX } from '@solidjs/web'
import {
  type Accessor,
  createContext,
  createEffect,
  createMemo,
  For,
  onCleanup,
  useContext,
} from 'solid-js'
import {
  activeAnchor,
  clearActiveAnchor,
  ensureRouteAnchorCaptured,
  ensureScrollTracker,
  windowScrollY,
} from './anchor'
import { rhythmValue as editorValue } from './config'
import {
  createPresence,
  DEFAULT_ENTER_BEATS,
  DEFAULT_HANDOFF_LEAD,
  DEFAULT_TRAVEL_BEATS,
  type PresenceState,
  surroundStaggerEnvelope,
} from './core'
import { createPresenceHandoffController, type PresenceHandoffControllerOptions } from './solid'

export interface SurroundStyleOptions {
  /** 第2段レイアウト時の出現順 (0 = ヘッダ直下, 1 = 概要/左ガター, 2 = 画像/リンク, 3 = 年表) */
  stagger?: number
  /** レイアウト時の流入軸 ('up' = 下から組まれる, 'left' = 左から滑り込む) */
  axis?: 'up' | 'left'
}

export interface PresenceSlotContextValue {
  presence: Accessor<PresenceState>
  isOutgoing: Accessor<boolean>
  anchorProjectId: Accessor<string | null>
  isOutgoingAnchor: (projectId: string, part?: 'icon' | 'name') => boolean
  surroundStyle: (opts?: SurroundStyleOptions) => JSX.CSSProperties
}

const PresenceSlotContext = createContext<PresenceSlotContextValue>()

export function usePresenceSlot(): PresenceSlotContextValue | undefined {
  return useContext(PresenceSlotContext)
}

export interface PresenceStageProps<K extends string = string>
  extends PresenceHandoffControllerOptions<K> {
  activeKey: Accessor<K>
  render: (key: K, presence: Accessor<PresenceState>) => JSX.Element
  class?: string
  /** 入退場時の微リフト量 (px)。省略時は `presence.liftPx` (既定 5px) */
  liftPx?: number
  /** ルート遷移用: configureRhythm.matchRoute で解決した Entity FLIP バトンパスを有効化する */
  enableRouteAnchor?: boolean
  /** ルート遷移用: 退場スロットが見かけのスクロール位置を保ったまま消えるようにする */
  preserveScrollOnExit?: boolean
}

export function PresenceStage<K extends string = string>(
  props: PresenceStageProps<K>,
): JSX.Element {
  if (props.preserveScrollOnExit) onCleanup(ensureScrollTracker())

  // 各スロットが active だった最後のスクロール位置を記憶し、退場開始時に凍結する
  const lastActiveScrollByKey = new Map<K, number>()
  const frozenExitScrollByKey = new Map<K, number>()

  createEffect(
    () => [props.activeKey(), windowScrollY()] as const,
    ([key, scrollY]) => {
      if (props.preserveScrollOnExit) lastActiveScrollByKey.set(key, scrollY)
    },
  )

  const handoff = createPresenceHandoffController(props.activeKey, {
    initialPhase: props.initialPhase,
    enterBeats: () => {
      const baseEnter =
        props.enterBeats?.() ?? editorValue('presence.enterBeats', DEFAULT_ENTER_BEATS)
      if (props.enableRouteAnchor && activeAnchor()) {
        const travel = editorValue('presence.travelBeats', DEFAULT_TRAVEL_BEATS)
        return travel + baseEnter * 0.65
      }
      return baseEnter
    },
    exitBeats: props.exitBeats,
    lead: props.lead,
    shouldImmediateEnter: (prevKey, nextKey) => {
      if (props.preserveScrollOnExit) {
        const snap = activeAnchor()
        const exitY =
          snap && snap.fromRoute === prevKey
            ? snap.fromScrollY
            : (lastActiveScrollByKey.get(prevKey) ??
              (typeof window !== 'undefined' ? window.scrollY : 0))
        frozenExitScrollByKey.set(prevKey, exitY)
      }
      if (props.shouldImmediateEnter?.(prevKey, nextKey)) return true
      if (props.enableRouteAnchor) {
        return ensureRouteAnchorCaptured(prevKey, nextKey)
      }
      return false
    },
    onSettled: () => {
      frozenExitScrollByKey.clear()
      if (props.enableRouteAnchor) {
        clearActiveAnchor()
      }
      props.onSettled?.()
    },
  })

  const slotKeys = createMemo<readonly K[]>(() => handoff().slots.map((s) => s.key), {
    equals: (a, b) => a.length === b.length && a.every((v, i) => v === b[i]),
  })

  return (
    <div
      class={props.class}
      style={{ display: 'grid', 'grid-template-columns': 'minmax(0, 1fr)', 'align-items': 'start' }}
    >
      <For each={slotKeys()}>
        {(key) => {
          const presence = createMemo<PresenceState>(
            () => handoff().slots.find((s) => s.key === key)?.presence ?? createPresence('gone'),
          )
          const isOutgoing = () => key !== handoff().activeKey
          const isSettledDwelling = () => !isOutgoing() && presence().phase === 'dwelling'

          const anchorProjectId = createMemo<string | null>(() => {
            if (!props.enableRouteAnchor) return null
            const snap = activeAnchor()
            if (!snap) return null
            if (snap.fromRoute === key || snap.toRoute === key) {
              return snap.projectId
            }
            return null
          })

          const isOutgoingAnchor = (projectId: string, part?: 'icon' | 'name'): boolean => {
            if (!isOutgoing() || anchorProjectId() !== projectId) return false
            const snap = activeAnchor()
            if (!snap) return false
            if (part === 'icon') return snap.iconConsumed
            if (part === 'name') return snap.nameConsumed
            return snap.consumed
          }

          const surroundStyle = (opts?: SurroundStyleOptions): JSX.CSSProperties => {
            if (!anchorProjectId() || isOutgoing() || isSettledDwelling()) {
              return {}
            }
            const p = presence()
            const lead = props.lead?.() ?? editorValue('presence.lead', DEFAULT_HANDOFF_LEAD)
            const env = surroundStaggerEnvelope(p.progress, lead, opts?.stagger ?? 0)
            const lift = props.liftPx ?? editorValue('presence.liftPx', 5)
            const dir = activeAnchor()?.direction

            // リスト帰還時 (to-list) や明示 left 指定時は左からすっと合流し、詳細構築時は下からレイアウト展開する
            const useLeftAxis =
              opts?.axis === 'left' || (opts?.axis === undefined && dir === 'to-list')
            const tx = useLeftAxis ? -(1 - env) * 22 : 0
            const ty = useLeftAxis ? 0 : (1 - env) * (lift * 1.8)

            return {
              opacity: String(Number(env.toFixed(4))),
              transform: `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`,
              'will-change': 'opacity, transform',
            }
          }

          const slotStyle = (): JSX.CSSProperties => {
            if (isSettledDwelling()) {
              return { 'grid-area': '1 / 1', position: 'relative', 'z-index': '2' }
            }

            // 共有 Anchor 着地中の入場スロット: 外枠は透過・変形させず Anchor を最前面で不透明のまま2段階滑空させる
            if (!isOutgoing() && anchorProjectId()) {
              return { 'grid-area': '1 / 1', position: 'relative', 'z-index': '2' }
            }

            const p = presence()
            const lift = props.liftPx ?? editorValue('presence.liftPx', 5)

            if (isOutgoing()) {
              const scrollComp = props.preserveScrollOnExit
                ? windowScrollY() - (frozenExitScrollByKey.get(key) ?? windowScrollY())
                : 0
              const snap = activeAnchor()
              // リスト行から詳細へ抜ける第1段では、選ばれた Entity の右ステップと対称に他のリスト要素を左へ退場させる
              const exitX =
                anchorProjectId() && snap?.direction === 'to-detail'
                  ? -(1 - p.eased) * 38
                  : anchorProjectId() && snap?.direction === 'to-list'
                    ? (1 - p.eased) * 18
                    : 0
              const offsetY =
                anchorProjectId() && snap?.direction === 'to-detail'
                  ? scrollComp
                  : scrollComp - (1 - p.eased) * lift * 0.6
              return {
                'grid-area': '1 / 1',
                position: 'relative',
                'z-index': '1',
                opacity: String(Number(p.eased.toFixed(4))),
                transform: `translate3d(${exitX.toFixed(2)}px, ${offsetY.toFixed(2)}px, 0)`,
                'will-change': 'opacity, transform',
                'pointer-events': 'none',
                ...(props.preserveScrollOnExit ? { height: '0px', overflow: 'visible' } : {}),
              }
            }

            const offsetY = (1 - p.eased) * lift
            return {
              'grid-area': '1 / 1',
              position: 'relative',
              'z-index': '2',
              opacity: String(Number(p.eased.toFixed(4))),
              transform: `translate3d(0, ${offsetY.toFixed(2)}px, 0)`,
              'will-change': 'opacity, transform',
            }
          }

          const ctxValue: PresenceSlotContextValue = {
            presence,
            isOutgoing,
            anchorProjectId,
            isOutgoingAnchor,
            surroundStyle,
          }

          return (
            <PresenceSlotContext value={ctxValue}>
              <div
                data-presence-key={key}
                data-presence-phase={presence().phase}
                data-presence-active={!isOutgoing() ? 'true' : undefined}
                inert={isOutgoing() || undefined}
                aria-hidden={isOutgoing() ? 'true' : undefined}
                style={slotStyle()}
              >
                {props.render(key, presence)}
              </div>
            </PresenceSlotContext>
          )
        }}
      </For>
    </div>
  )
}
