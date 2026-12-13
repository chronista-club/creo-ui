import type { Component } from 'solid-js'

/** App 定義の分類タグ */
export type RailAspect = string

/** Rail column 内の上下起点 (default: `'top'`) */
export type RailAnchor = 'top' | 'bottom'

/** Rail registry の 1 エントリ定義 (`icon` / `peek` は consumer 供給の SolidJS component) */
export interface RailDef {
  id: string
  icon: Component
  /** i18n key (`resolveLabel` 未指定時はそのまま `aria-label` に使用) */
  labelKey: string
  /** 主 route (`selectRailId` の照合対象) */
  route: string
  peek: Component
  /** Rail column での昇順表示順 */
  order: number
  aspect?: RailAspect
  anchor?: RailAnchor
}

/** `order` 昇順に並べた非破壊コピーを返す */
export function railsByOrder(registry: readonly RailDef[]): RailDef[] {
  return [...registry].sort((a, b) => a.order - b.order)
}

/** `id` から `RailDef` を検索する (未指定・未発見時は `undefined`) */
export function railById(
  registry: readonly RailDef[],
  id: string | undefined,
): RailDef | undefined {
  if (!id) return undefined
  return registry.find((rail) => rail.id === id)
}

/**
 * `pathname` から path-segment 境界の最長 prefix 一致で選択中 Rail ID を導出する。
 * いずれの `route` にも一致しなければ `undefined` を返す。
 */
export function selectRailId(pathname: string, registry: readonly RailDef[]): string | undefined {
  let best: RailDef | undefined
  for (const rail of registry) {
    const isPrefix = pathname === rail.route || pathname.startsWith(`${rail.route}/`)
    if (!isPrefix) continue
    if (!best || rail.route.length > best.route.length) {
      best = rail
    }
  }
  return best?.id
}
