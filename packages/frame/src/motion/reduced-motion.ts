let cachedReducedMotion: boolean | null = null

/** `prefers-reduced-motion: reduce` を返す (SSR 環境では `false`、結果は memoize) */
export function respectsReducedMotion(): boolean {
  if (typeof window === 'undefined') return false
  if (cachedReducedMotion !== null) return cachedReducedMotion
  cachedReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  return cachedReducedMotion
}

/** `prefers-reduced-motion` の変化を購読して cache を更新し、unsubscribe 関数を返す */
export function watchReducedMotion(callback: (reduced: boolean) => void): () => void {
  if (typeof window === 'undefined') return () => {}
  const mq = window.matchMedia('(prefers-reduced-motion: reduce)')
  const handler = (e: MediaQueryListEvent): void => {
    cachedReducedMotion = e.matches
    callback(e.matches)
  }
  mq.addEventListener('change', handler)
  return () => mq.removeEventListener('change', handler)
}

/** Test 用 cache 無効化 */
export function _resetReducedMotionCache(): void {
  cachedReducedMotion = null
}
