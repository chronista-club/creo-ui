/** 1 要素の姿勢 (px / deg、`order: 'xy'` = rotateX → rotateY) */
export interface Pose {
  x?: number
  y?: number
  z?: number
  rx?: number
  ry?: number
  order?: 'xy' | 'yx'
  scale?: number
  opacity?: number
}

/** Clip 内の 1 要素の A → B 遷移 (`target` は `createTimeline` の `resolve` に渡す識別子) */
export interface ClipPart {
  target: string
  a: Pose
  b: Pose
  /** CSS easing (省略時は timeline 全体の easing) */
  easing?: string
}

/** 進行度 `t` ([0, 1]) を持つ入れ子アニメーション単位 */
export interface Clip {
  id: string
  /** Inspector 表示名 (省略時は `id`) */
  label?: string
  parts?: readonly ClipPart[]
  children?: readonly Placement[]
}

/** 子の `t` [0, 1] を親の `t` 上の区間 `at` (`0 <= start <= end <= 1`) に配置 */
export interface Placement {
  clip: Clip
  at: readonly [number, number]
  /** 配置識別子 (省略時は `clip.id`、同一 Clip を複数配置する場合は一意指定必須) */
  key?: string
}

/** 絶対区間 [0, 1] に展開された `ClipPart` */
export interface FlatPart {
  key: string
  part: ClipPart
  start: number
  end: number
}

/** 絶対区間 [0, 1] に展開された `Clip` (`depth` は root=0) */
export interface FlatClip {
  key: string
  clip: Clip
  start: number
  end: number
  depth: number
  parentStart: number
  parentEnd: number
}

const validAt = (at: readonly [number, number]): boolean =>
  at[0] >= 0 && at[1] <= 1 && at[0] <= at[1]

/** Clip の木を絶対区間 [0, 1] つきの平坦な配列に深さ優先展開 (重複 key は Error、範囲外 at は RangeError) */
export function flattenClip(root: Clip): { parts: FlatPart[]; clips: FlatClip[] } {
  const parts: FlatPart[] = []
  const clips: FlatClip[] = []
  const seen = new Set<string>()
  const walk = (
    clip: Clip,
    key: string,
    start: number,
    end: number,
    parent: [number, number],
    depth: number,
  ): void => {
    if (seen.has(key))
      throw new Error(
        `Clip "${key}": key が重なっている (同じ子を 2 度置くなら Placement.key で分ける)`,
      )
    seen.add(key)
    clips.push({ key, clip, start, end, depth, parentStart: parent[0], parentEnd: parent[1] })
    for (const part of clip.parts ?? []) parts.push({ key, part, start, end })
    const len = end - start
    for (const child of clip.children ?? []) {
      const childKey = child.key ?? child.clip.id
      if (!validAt(child.at)) {
        throw new RangeError(
          `Clip "${childKey}": at [${child.at[0]}, ${child.at[1]}] は [0, 1] の中で start ≤ end にする`,
        )
      }
      walk(
        child.clip,
        childKey,
        start + child.at[0] * len,
        start + child.at[1] * len,
        [start, end],
        depth + 1,
      )
    }
  }
  walk(root, root.id, 0, 1, [0, 1], 0)
  return { parts, clips }
}

/** 指定 `key` の `at` を更新した新しい `Clip` 木を返す (immutable、未発見時は Error) */
export function setPlacement(root: Clip, key: string, at: readonly [number, number]): Clip {
  let found = false
  const visit = (clip: Clip): Clip => {
    if (!clip.children) return clip
    return {
      ...clip,
      children: clip.children.map((p) => {
        const next = { ...p, clip: visit(p.clip) }
        if ((p.key ?? p.clip.id) === key) {
          found = true
          next.at = at
        }
        return next
      }),
    }
  }
  const next = visit(root)
  if (!found) throw new Error(`setPlacement: 置き場 "${key}" が無い`)
  return next
}

export type DragHandle = 'start' | 'end' | 'move'

/** 親の `t` 上のドラッグ量 `delta` を [0, 1] 範囲・`start <= end` を保って新しい `at` に変換 (`step` 指定時は丸め) */
export function dragPlacement(
  handle: DragHandle,
  at: readonly [number, number],
  delta: number,
  step?: number,
): [number, number] {
  const snap = (v: number): number => (step ? Math.round(v / step) * step : v)
  const [s, e] = at
  if (handle === 'move') {
    const d = Math.min(1 - e, Math.max(-s, snap(delta)))
    return [s + d, e + d]
  }
  if (handle === 'start') return [Math.min(e, Math.max(0, s + snap(delta))), e]
  return [s, Math.max(s, Math.min(1, e + snap(delta)))]
}

const clamp01 = (v: number): number => Math.min(1, Math.max(0, v))

/** 全体の `t` を絶対区間 `[start, end]` のローカル `t` ([0, 1]) に正規化 */
export function localT(t: number, start: number, end: number): number {
  if (end <= start) return t >= end ? 1 : 0
  return clamp01((t - start) / (end - start))
}

const GEOMETRY = ['x', 'y', 'z', 'rx', 'ry', 'scale'] as const

/**
 * `Pose` A/B を同一プロパティ集合の WAAPI keyframe 対に変換。
 * 幾何指定が無い場合は `transform` を出力しない (opacity のみの part が別 transform を上書きするのを防ぐ)。
 */
export function poseKeyframes(a: Pose, b: Pose): [Keyframe, Keyframe] {
  const hasGeometry = GEOMETRY.some((k) => k in a || k in b)
  const hasOpacity = 'opacity' in a || 'opacity' in b
  const one = (p: Pose): Keyframe => {
    const kf: Keyframe = {}
    if (hasGeometry) {
      const rx = `rotateX(${p.rx ?? 0}deg)`
      const ry = `rotateY(${p.ry ?? 0}deg)`
      const rot = (p.order ?? 'xy') === 'xy' ? `${rx} ${ry}` : `${ry} ${rx}`
      kf.transform = `translate3d(${p.x ?? 0}px, ${p.y ?? 0}px, ${p.z ?? 0}px) ${rot} scale(${p.scale ?? 1})`
    }
    if (hasOpacity) kf.opacity = p.opacity ?? 1
    return kf
  }
  return [one(a), one(b)]
}

/** 絶対区間 `[start, end]` を WAAPI keyframe の `offset` ([0, start, end, 1]) に焼き込む */
export function bakeKeyframes(
  a: Pose,
  b: Pose,
  start: number,
  end: number,
  easing?: string,
): Keyframe[] {
  const [ka, kb] = poseKeyframes(a, b)
  return [
    { ...ka, offset: 0 },
    easing ? { ...ka, offset: start, easing } : { ...ka, offset: start },
    { ...kb, offset: Math.max(start, end) },
    { ...kb, offset: 1 },
  ]
}
