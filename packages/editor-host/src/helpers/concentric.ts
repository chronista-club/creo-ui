/** Compute nested child border-radius (`calc(parentRadius - padding)`) for concentric corners. */
export function concentric(parentRadius: string, padding: string): string {
  return `calc(${parentRadius} - ${padding})`
}

/** Token-key shorthand for `concentric('var(--radius-<key>)', 'var(--spacing-<key>)')`. */
export function concentricTokens(
  radiusKey: string,
  paddingKey: string,
  opts: { radiusPrefix?: string; paddingPrefix?: string } = {},
): string {
  const radiusPrefix = opts.radiusPrefix ?? '--radius-'
  const paddingPrefix = opts.paddingPrefix ?? '--spacing-'
  return concentric(`var(${radiusPrefix}${radiusKey})`, `var(${paddingPrefix}${paddingKey})`)
}
