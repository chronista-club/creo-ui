export interface RhythmConfig {
  /** Editor やアプリ状態から数値パラメータを読む。無効な値は既定値へ戻す。 */
  getParam?: (key: string, fallback: number) => number
  /** アプリの route から共有 Entity を解決する。 */
  matchRoute?: (from: string, to: string) => RouteAnchorMatch | null
  routeFor?: (entityId: string, direction: 'to-detail' | 'to-list') => string
}

export interface RouteAnchorMatch {
  entityId: string
  direction: 'to-detail' | 'to-list'
}

let current: RhythmConfig = {}

export function configureRhythm(config: RhythmConfig): () => void {
  const previous = current
  current = config
  return () => {
    if (current === config) current = previous
  }
}

export function rhythmValue(key: string, fallback: number): number {
  const value = current.getParam?.(key, fallback)
  return value !== undefined && Number.isFinite(value) ? value : fallback
}

export function rhythmRouteAnchor(from: string, to: string): RouteAnchorMatch | null {
  return current.matchRoute?.(from, to) ?? null
}

export function rhythmRouteFor(
  entityId: string,
  direction: RouteAnchorMatch['direction'],
): string | undefined {
  return current.routeFor?.(entityId, direction)
}
