import { type Accessor, createSignal } from 'solid-js'

/**
 * ピン留めタブ × N ＋ 未ピン追従プレビュー × 1 の不変スナップショット。
 * Swift 版 `CUPinnableTabState` (`Codable`) と同じ JSON キー (`pinnedIDs` / `previewID` / `activeID`) を持つ。
 *
 * 不変条件（すべての生成・遷移・デコード後に成立）:
 * 1. `pinnedIDs` に重複はない
 * 2. `previewID` は `pinnedIDs` と重複しない
 * 3. タブが 1 件以上あれば `activeID` は `orderedIDs` に含まれ、0 件なら `null`
 */
export interface CUPinnableTabSnapshot<ID = string> {
  readonly pinnedIDs: readonly ID[]
  readonly previewID: ID | null
  readonly activeID: ID | null
}

export interface CUPinnableTabInit<ID = string> {
  readonly pinnedIDs?: readonly ID[] | null
  readonly previewID?: ID | null
  readonly activeID?: ID | null
}

function freezeSnapshot<ID>(
  pinned: readonly ID[],
  preview: ID | null,
  active: ID | null,
): CUPinnableTabSnapshot<ID> {
  return Object.freeze({
    pinnedIDs: Object.freeze([...pinned]),
    previewID: preview,
    activeID: active,
  })
}

/** 表示順（ピン留め一覧の末尾にプレビュー枠が最大 1 件並ぶ）。 */
export function orderedPinnableTabIDs<ID>(state: CUPinnableTabSnapshot<ID>): ID[] {
  return state.previewID !== null ? [...state.pinnedIDs, state.previewID] : [...state.pinnedIDs]
}

/** 指定 ID がピン留め済みか判定する。 */
export function isPinnableTabPinned<ID>(state: CUPinnableTabSnapshot<ID>, id: ID): boolean {
  return state.pinnedIDs.includes(id)
}

/** 任意の初期値を不変条件に合うよう正規化して `CUPinnableTabSnapshot` を生成する。 */
export function createPinnableTabSnapshot<ID = string>(
  init?: CUPinnableTabInit<ID>,
): CUPinnableTabSnapshot<ID> {
  const seen = new Set<ID>()
  const pinned: ID[] = []
  for (const id of init?.pinnedIDs ?? []) {
    if (!seen.has(id)) {
      seen.add(id)
      pinned.push(id)
    }
  }
  const rawPreview = init?.previewID ?? null
  const preview = rawPreview !== null && !seen.has(rawPreview) ? rawPreview : null
  const ordered = preview !== null ? [...pinned, preview] : pinned
  const rawActive = init?.activeID ?? null
  const active =
    rawActive !== null && ordered.includes(rawActive) ? rawActive : (ordered[0] ?? null)
  return freezeSnapshot(pinned, preview, active)
}

/**
 * `JSON.parse` 済み値または JSON 文字列から壊れた不変条件を正規化して復元する。
 * `localStorage` や外部通信からの復元用。
 */
export function parsePinnableTabSnapshot<ID = string>(
  raw: unknown,
  isValidID: (value: unknown) => value is ID = ((v: unknown): v is ID =>
    typeof v === 'string' || typeof v === 'number') as (value: unknown) => value is ID,
): CUPinnableTabSnapshot<ID> {
  let parsed: unknown = raw
  if (typeof raw === 'string') {
    try {
      parsed = JSON.parse(raw)
    } catch {
      return createPinnableTabSnapshot<ID>()
    }
  }
  if (!parsed || typeof parsed !== 'object') {
    return createPinnableTabSnapshot<ID>()
  }
  const rec = parsed as Record<string, unknown>
  const pinnedIDs = Array.isArray(rec.pinnedIDs) ? rec.pinnedIDs.filter(isValidID) : []
  const previewID = isValidID(rec.previewID) ? rec.previewID : null
  const activeID = isValidID(rec.activeID) ? rec.activeID : null
  return createPinnableTabSnapshot<ID>({ pinnedIDs, previewID, activeID })
}

/** 選択に追従する。ピン留め済みならそのタブを活性化し、未ピンならプレビュー枠を置き換える。 */
export function focusPinnableTab<ID>(
  state: CUPinnableTabSnapshot<ID>,
  id: ID,
): CUPinnableTabSnapshot<ID> {
  if (isPinnableTabPinned(state, id)) {
    if (state.activeID === id) return state
    return freezeSnapshot(state.pinnedIDs, state.previewID, id)
  }
  if (state.previewID === id && state.activeID === id) return state
  return freezeSnapshot(state.pinnedIDs, id, id)
}

/** ピン留めする。プレビュー枠なら固定タブへ昇格し、新規 ID なら末尾に追加して活性化する。 */
export function pinPinnableTab<ID>(
  state: CUPinnableTabSnapshot<ID>,
  id: ID,
): CUPinnableTabSnapshot<ID> {
  if (isPinnableTabPinned(state, id)) return state
  const nextPreview = state.previewID === id ? null : state.previewID
  return freezeSnapshot([...state.pinnedIDs, id], nextPreview, id)
}

/**
 * ピン留めを外す。活性中のタブならプレビュー枠へ降格して表示を維持し、
 * 非活性タブならタブ一覧から取り除く。
 */
export function unpinPinnableTab<ID>(
  state: CUPinnableTabSnapshot<ID>,
  id: ID,
): CUPinnableTabSnapshot<ID> {
  if (!isPinnableTabPinned(state, id)) return state
  const nextPinned = state.pinnedIDs.filter((item) => item !== id)
  const nextPreview = state.activeID === id ? id : state.previewID
  return freezeSnapshot(nextPinned, nextPreview, state.activeID)
}

/** ピン留め状態をトグルする。 */
export function togglePinnableTab<ID>(
  state: CUPinnableTabSnapshot<ID>,
  id: ID,
): CUPinnableTabSnapshot<ID> {
  return isPinnableTabPinned(state, id) ? unpinPinnableTab(state, id) : pinPinnableTab(state, id)
}

function repairActiveID<ID>(
  previousOrder: readonly ID[],
  previousActive: ID | null,
  nextPinned: readonly ID[],
  nextPreview: ID | null,
): ID | null {
  const current = nextPreview !== null ? [...nextPinned, nextPreview] : [...nextPinned]
  if (previousActive !== null && current.includes(previousActive)) {
    return previousActive
  }
  if (current.length === 0) return null

  const survivors = new Set<ID>(current)
  const rawOldIndex = previousActive !== null ? previousOrder.indexOf(previousActive) : 0
  const oldIndex = rawOldIndex >= 0 ? rawOldIndex : 0
  let survivorsBefore = 0
  for (let i = 0; i < oldIndex; i++) {
    const candidate = previousOrder[i]
    if (candidate !== undefined && survivors.has(candidate)) {
      survivorsBefore++
    }
  }
  return current[Math.min(survivorsBefore, current.length - 1)] ?? null
}

/** タブを閉じる。活性中だった場合は右隣（無ければ左隣）へフォールバックする。 */
export function closePinnableTab<ID>(
  state: CUPinnableTabSnapshot<ID>,
  id: ID,
): CUPinnableTabSnapshot<ID> {
  const before = orderedPinnableTabIDs(state)
  if (!before.includes(id)) return state
  const nextPinned = state.pinnedIDs.filter((item) => item !== id)
  const nextPreview = state.previewID === id ? null : state.previewID
  const nextActive = repairActiveID(before, state.activeID, nextPinned, nextPreview)
  return freezeSnapshot(nextPinned, nextPreview, nextActive)
}

/** `validIDs` に含まれない孤児タブを一括除去し、活性タブを最寄りの残存タブへ補正する。 */
export function prunePinnableTabs<ID>(
  state: CUPinnableTabSnapshot<ID>,
  validIDs: ReadonlySet<ID> | readonly ID[],
): CUPinnableTabSnapshot<ID> {
  const keep = validIDs instanceof Set ? validIDs : new Set<ID>(validIDs)
  const before = orderedPinnableTabIDs(state)
  const nextPinned = state.pinnedIDs.filter((item) => keep.has(item))
  const nextPreview = state.previewID !== null && keep.has(state.previewID) ? state.previewID : null
  if (
    nextPinned.length === state.pinnedIDs.length &&
    nextPreview === state.previewID &&
    (state.activeID === null || keep.has(state.activeID))
  ) {
    return state
  }
  const nextActive = repairActiveID(before, state.activeID, nextPinned, nextPreview)
  return freezeSnapshot(nextPinned, nextPreview, nextActive)
}

export interface CUPinnableTabController<ID = string> {
  readonly state: Accessor<CUPinnableTabSnapshot<ID>>
  readonly orderedIDs: Accessor<readonly ID[]>
  readonly pinnedIDs: Accessor<readonly ID[]>
  readonly previewID: Accessor<ID | null>
  readonly activeID: Accessor<ID | null>
  readonly isPinned: (id: ID) => boolean
  readonly focus: (id: ID) => void
  readonly pin: (id: ID) => void
  readonly unpin: (id: ID) => void
  readonly togglePin: (id: ID) => void
  readonly close: (id: ID) => void
  readonly prune: (validIDs: ReadonlySet<ID> | readonly ID[]) => void
  readonly reset: (next?: CUPinnableTabInit<ID>) => void
}

/** `CUPinnableTabSnapshot` を Solid signal として扱うリアクティブ controller。 */
export function createPinnableTabState<ID = string>(
  initial?: CUPinnableTabInit<ID>,
): CUPinnableTabController<ID> {
  let currentState = createPinnableTabSnapshot(initial)
  const [stateSig, setStateSig] = createSignal<CUPinnableTabSnapshot<ID>>(currentState, {
    ownedWrite: true,
  })
  const state = (): CUPinnableTabSnapshot<ID> => {
    stateSig()
    return currentState
  }
  const commit = (
    updater:
      | CUPinnableTabSnapshot<ID>
      | ((prev: CUPinnableTabSnapshot<ID>) => CUPinnableTabSnapshot<ID>),
  ): void => {
    currentState = typeof updater === 'function' ? updater(currentState) : updater
    setStateSig(currentState)
  }

  return {
    state,
    orderedIDs: () => orderedPinnableTabIDs(state()),
    pinnedIDs: () => state().pinnedIDs,
    previewID: () => state().previewID,
    activeID: () => state().activeID,
    isPinned: (id) => isPinnableTabPinned(state(), id),
    focus: (id) => commit((prev) => focusPinnableTab(prev, id)),
    pin: (id) => commit((prev) => pinPinnableTab(prev, id)),
    unpin: (id) => commit((prev) => unpinPinnableTab(prev, id)),
    togglePin: (id) => commit((prev) => togglePinnableTab(prev, id)),
    close: (id) => commit((prev) => closePinnableTab(prev, id)),
    prune: (validIDs) => commit((prev) => prunePinnableTabs(prev, validIDs)),
    reset: (next) => commit(createPinnableTabSnapshot(next)),
  }
}
