/**
 * rhythm/anchor — シーン間を 2 段階で旅する共有 Entity (アイコン + 名前) の空間遷移
 *
 * ダイレクトな 2 点間斜め移動ではなく、以下の 2 段階で呼吸をつくる:
 *   往路 (`to-detail`):
 *     ① 分離: 選んだ「アイコン + 名前」がその高さのまま真横(右)へ一歩出ると同時に、他要素は左へ退場
 *     ② 構築: 舞台が空いたあと Entity が主役席へ収まりつつ、追加要素と一緒に上からレイアウト展開
 *   復路 (`to-list`):
 *     ① 収束: 周囲詳細が畳まれつつ Entity が右列上で対象行の高さ・行サイズへ降りる
 *     ② 合流: 真横(左)の元の列へ滑り込み、左から戻ってくる兄弟行と合流
 *
 * memory: mem_1Chxtv8zQD2dJtyPmQ5G8g
 */

import { measureRect, respectsReducedMotion } from '@chronista-club/creo-ui-frame/motion'
import { createSignal } from 'solid-js'
import { rhythmValue as editorValue, rhythmRouteAnchor, rhythmRouteFor } from './config'
import {
  type AnchorBox,
  computeStagedAnchorPoses,
  DEFAULT_TRAVEL_BEATS,
  travelDurationMs,
} from './core'
import { DEFAULT_BPM as SCENE_BPM } from './tempo'

export type AnchorDirection = 'to-detail' | 'to-list'

export interface EntityAnchorSnapshot {
  projectId: string
  direction: AnchorDirection
  fromRoute: string
  toRoute: string
  iconRect: DOMRect | null
  nameRect: DOMRect | null
  fromScrollY: number
  capturedAt: number
  consumed: boolean
  iconConsumed: boolean
  nameConsumed: boolean
}

const [anchorSignal, setAnchorSignal] = createSignal<EntityAnchorSnapshot | null>(null)
let currentAnchor: EntityAnchorSnapshot | null = null
const activeAnchor = (): EntityAnchorSnapshot | null => {
  anchorSignal() // Solid の購読を維持し、同一ターンの公開 API は同期 snapshot を返す
  return currentAnchor
}
const setActiveAnchor = (next: EntityAnchorSnapshot | null): void => {
  currentAnchor = next
  setAnchorSignal(next)
}
let currentScrollY = typeof window !== 'undefined' ? window.scrollY : 0
const [scrollSignal, setScrollSignal] = createSignal(currentScrollY)
const windowScrollY = (): number => {
  scrollSignal()
  return currentScrollY
}
const setWindowScrollY = (next: number): void => {
  currentScrollY = next
  setScrollSignal(next)
}

let scrollSubscribers = 0
let lastListScrollY = 0

export function getLastListScrollY(): number {
  return lastListScrollY
}

export function syncWindowScrollY(): number {
  if (typeof window === 'undefined') return 0
  const y = window.scrollY
  setWindowScrollY(y)
  return y
}

const onScroll = () => setWindowScrollY(window.scrollY)

export function ensureScrollTracker(): () => void {
  if (typeof window === 'undefined') return () => {}
  syncWindowScrollY()
  if (scrollSubscribers++ === 0) window.addEventListener('scroll', onScroll, { passive: true })
  let released = false
  return () => {
    if (released) return
    released = true
    scrollSubscribers = Math.max(0, scrollSubscribers - 1)
    if (scrollSubscribers === 0) window.removeEventListener('scroll', onScroll)
  }
}

export { activeAnchor, windowScrollY }

function queryEntityElement(
  scope: ParentNode,
  attr: 'data-entity-icon' | 'data-entity-name',
  projectId: string,
): HTMLElement | null {
  return scope.querySelector<HTMLElement>(`[${attr}="${CSS.escape(projectId)}"]`)
}

export function captureProjectAnchor(
  projectId: string,
  direction: AnchorDirection,
  options: { scope?: ParentNode; fromRoute?: string; toRoute?: string } = {},
): EntityAnchorSnapshot | null {
  if (typeof document === 'undefined' || typeof window === 'undefined') return null

  const scope =
    options.scope ??
    document.querySelector<HTMLElement>('[data-presence-active="true"]') ??
    document

  const iconEl = queryEntityElement(scope, 'data-entity-icon', projectId)
  const nameEl = queryEntityElement(scope, 'data-entity-name', projectId)
  if (!iconEl && !nameEl) return null

  if (direction === 'to-detail') {
    lastListScrollY = window.scrollY
  }

  const snap: EntityAnchorSnapshot = {
    projectId,
    direction,
    fromRoute: options.fromRoute ?? window.location.pathname,
    toRoute: options.toRoute ?? rhythmRouteFor(projectId, direction) ?? window.location.pathname,
    iconRect: iconEl ? measureRect(iconEl) : null,
    nameRect: nameEl ? measureRect(nameEl) : null,
    fromScrollY: window.scrollY,
    capturedAt: performance.now(),
    consumed: false,
    iconConsumed: false,
    nameConsumed: false,
  }
  setActiveAnchor(snap)
  return snap
}

export function ensureRouteAnchorCaptured(prevRoute: string, nextRoute: string): boolean {
  const cur = activeAnchor()
  if (
    cur &&
    !cur.consumed &&
    cur.toRoute === nextRoute &&
    performance.now() - cur.capturedAt < 1200
  ) {
    return true
  }

  if (typeof document === 'undefined') return false

  const match = rhythmRouteAnchor(prevRoute, nextRoute)
  if (match) {
    const prevSlot =
      document.querySelector<HTMLElement>(`[data-presence-key="${CSS.escape(prevRoute)}"]`) ??
      document
    return Boolean(
      captureProjectAnchor(match.entityId, match.direction, {
        scope: prevSlot,
        fromRoute: prevRoute,
        toRoute: nextRoute,
      }),
    )
  }

  if (cur) {
    setActiveAnchor(null)
  }
  return false
}

export function clearActiveAnchor(): void {
  if (activeAnchor() !== null) {
    setActiveAnchor(null)
  }
}

function cancelElementAnimations(el: HTMLElement | null): void {
  if (!el || typeof el.getAnimations !== 'function') return
  for (const anim of el.getAnimations()) {
    anim.cancel()
  }
}

function animateStagedElement(
  el: HTMLElement,
  from: AnchorBox,
  to: AnchorBox,
  direction: AnchorDirection,
  sharedStepX: number | undefined,
  duration: number,
): void {
  const poses = computeStagedAnchorPoses({
    from,
    to,
    direction,
    sharedStepX,
  })

  const segmentEasing = 'cubic-bezier(0.22, 1, 0.36, 1)'
  const keyframes: Keyframe[] = poses.map((pose, idx) => ({
    offset: pose.offset,
    transformOrigin: '0% 50%',
    transform: `translate3d(${pose.x.toFixed(2)}px, ${pose.y.toFixed(2)}px, 0) scale(${pose.scale.toFixed(4)})`,
    ...(idx < poses.length - 1 ? { easing: segmentEasing } : {}),
  }))

  el.animate(keyframes, {
    duration,
    fill: 'backwards',
  })
}

export function playProjectAnchorFlip(
  projectId: string,
  direction: AnchorDirection,
  scope: ParentNode,
): boolean {
  const snap = activeAnchor()
  if (!snap || snap.consumed || snap.projectId !== projectId || snap.direction !== direction) {
    return false
  }

  if (respectsReducedMotion()) {
    setActiveAnchor({
      ...snap,
      consumed: true,
      iconConsumed: Boolean(snap.iconRect),
      nameConsumed: Boolean(snap.nameRect),
    })
    return true
  }

  const bpm = editorValue('pulse.bpm', SCENE_BPM)
  const travelBeats = editorValue('presence.travelBeats', DEFAULT_TRAVEL_BEATS)
  const duration = travelDurationMs(bpm, travelBeats)

  const iconEl = queryEntityElement(scope, 'data-entity-icon', projectId)
  const nameEl = queryEntityElement(scope, 'data-entity-name', projectId)

  // 途中反転 (退場中の既存スロットへ戻る場合) でも着地座標を正確に測れるよう旧 WAAPI を先に解除する
  cancelElementAnimations(iconEl)
  cancelElementAnimations(nameEl)

  const iconTo = iconEl && snap.iconRect ? measureRect(iconEl) : null
  const nameTo = nameEl && snap.nameRect ? measureRect(nameEl) : null

  const willAnimateIcon = Boolean(iconEl && snap.iconRect && iconTo)
  const willAnimateName = Boolean(nameEl && snap.nameRect && nameTo)

  setActiveAnchor({
    ...snap,
    consumed: true,
    iconConsumed: willAnimateIcon,
    nameConsumed: willAnimateName,
  })

  // 各要素が自身の着地列 X (to.left) まで第1段でピタッと水平移動し、第2段では横ブレゼロで縦・スケール展開する
  if (willAnimateIcon && iconEl && snap.iconRect && iconTo) {
    animateStagedElement(iconEl, snap.iconRect, iconTo, direction, undefined, duration)
  }
  if (willAnimateName && nameEl && snap.nameRect && nameTo) {
    animateStagedElement(nameEl, snap.nameRect, nameTo, direction, undefined, duration)
  }
  return true
}
