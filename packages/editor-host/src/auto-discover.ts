import { type Owner, runWithOwner } from 'solid-js'
import { type Binder, bind } from './binder'
import { componentSelector, knobLabel, parseTweakVarName } from './component-id'
import { color, number } from './control'
import { cssVarNumberTarget, cssVarTarget } from './target'
import type { EditorHost, EditorScope, EditorSemantic } from './types'

const DEFAULT_PREFIXES = [
  '--color-',
  '--spacing-',
  '--margin-',
  '--radius-',
  '--typography-size-',
  '--typography-display-',
] as const

const COLOR_PATTERN = /^(#[0-9a-fA-F]{3,8}|rgb|hsl|oklch|oklab|color\()/
const NUMBER_WITH_UNIT_PATTERN = /^(-?\d+(?:\.\d+)?)(px|em|rem|%|s|ms)?$/

/** Options for scanning `:root` CSS variables into editor bindings. */
export interface AutoDiscoverOptions {
  prefixes?: readonly string[]
  semantic?: EditorSemantic
  skipExisting?: boolean
  placementOrderStart?: number
}

export interface DiscoveredVar {
  cssVar: string
  id: string
  value: string
  kind: 'color' | 'number' | 'unknown'
  numericValue?: number
  unit?: string
}

export function scanCssVars(prefixes: readonly string[] = DEFAULT_PREFIXES): DiscoveredVar[] {
  if (typeof document === 'undefined' || typeof getComputedStyle === 'undefined') {
    return []
  }
  const style = getComputedStyle(document.documentElement)
  const discovered: DiscoveredVar[] = []
  const seen = new Set<string>()

  for (let i = 0; i < style.length; i++) {
    const cssVar = style.item(i)
    if (!cssVar.startsWith('--')) continue
    if (!prefixes.some((p) => cssVar.startsWith(p))) continue
    if (seen.has(cssVar)) continue
    seen.add(cssVar)

    const raw = style.getPropertyValue(cssVar).trim()
    if (!raw) continue

    const info = inferType(cssVar, raw)
    discovered.push(info)
  }

  return discovered
}

function inferType(cssVar: string, raw: string): DiscoveredVar {
  const id = cssVarToId(cssVar)
  if (COLOR_PATTERN.test(raw)) {
    return { cssVar, id, value: raw, kind: 'color' }
  }
  const numMatch = raw.match(NUMBER_WITH_UNIT_PATTERN)
  if (numMatch) {
    return {
      cssVar,
      id,
      value: raw,
      kind: 'number',
      numericValue: Number.parseFloat(numMatch[1]),
      unit: numMatch[2] ?? '',
    }
  }
  return { cssVar, id, value: raw, kind: 'unknown' }
}

function cssVarToId(cssVar: string): string {
  return cssVar.replace(/^--/, '').replace(/-/g, '.')
}

function heuristicRange(value: number, unit = 'px'): { min: number; max: number; step: number } {
  // rem/em 1 unit ≈ 16px; use 0.1 step to avoid 8px slider jumps
  const relative = unit === 'rem' || unit === 'em'
  const abs = Math.abs(value)
  if (abs < 1) return { min: 0, max: 2, step: 0.05 }
  if (abs < 10) return { min: 0, max: value * 2 + 5, step: relative ? 0.1 : 0.5 }
  if (abs < 100) return { min: 0, max: value * 2 + 20, step: 1 }
  return { min: 0, max: value * 2 + 100, step: 10 }
}

export interface DiscoveredPlacement {
  label: string
  group?: string
  semantic: EditorSemantic
  order: number
  scope: EditorScope
  /** Clamp px sentinels (>512px) into a draggable slider range. */
  skipSentinel?: boolean
}

/** Bind a discovered CSS variable to a matching Target + Control (returns undefined for unknown types). */
export function bindDiscoveredVar(
  host: EditorHost,
  owner: Owner | null,
  d: DiscoveredVar,
  placement: DiscoveredPlacement,
): Binder | undefined {
  const run = <R>(fn: () => R): R | undefined =>
    owner ? (runWithOwner(owner, fn) as R | undefined) : fn()
  const { label, group, semantic, order, scope } = placement

  if (d.kind === 'color') {
    return run(() =>
      bind<string>({
        host,
        target: cssVarTarget(d.id, d.cssVar, d.value),
        control: color({ variant: 'picker' }),
        placement: { label, group, semantic, order, role: 'dev', scope },
      }),
    )
  }

  if (d.kind === 'number' && d.numericValue !== undefined) {
    const unit = d.unit || 'px'
    const { min, max, step, initial } = placement.skipSentinel
      ? sliderSpecFor(d.numericValue, unit)
      : { ...heuristicRange(d.numericValue, unit), initial: d.numericValue }
    return run(() =>
      bind<number>({
        host,
        target: cssVarNumberTarget(d.id, d.cssVar, initial, unit),
        control: number({ min, max, step, unit, variant: 'slider' }),
        placement: { label, group, semantic, order, role: 'dev', scope },
      }),
    )
  }

  return undefined
}

/** Scan `:root` CSS variables matching prefixes and bind them (`owner` preserves SolidJS cleanup scope). */
export function autoDiscover(
  host: EditorHost,
  owner: Owner | null,
  opts: AutoDiscoverOptions = {},
): Binder[] {
  const prefixes = opts.prefixes ?? DEFAULT_PREFIXES
  const semantic = opts.semantic ?? 'tool'
  const skipExisting = opts.skipExisting ?? true
  const orderStart = opts.placementOrderStart ?? 1000

  const discovered = scanCssVars(prefixes)
  const binders: Binder[] = []

  discovered.forEach((d, index) => {
    if (skipExisting && host.getField(d.id)) return
    const b = bindDiscoveredVar(host, owner, d, {
      label: d.id,
      semantic,
      order: orderStart + index,
      scope: 'token',
    })
    if (b) binders.push(b)
  })

  return binders
}

const TWEAK_PREFIX = '--_'

export interface TweakVarRef {
  cssVar: string
  fallback: string
}

export interface TweakDiscoverOptions {
  prefix?: string
  semantic?: EditorSemantic
  skipExisting?: boolean
  placementOrderStart?: number
  /** Only bind knobs whose `.creo-<component>` element exists in the current DOM (default: true). */
  requirePresence?: boolean
}

export function parseTweakVarRefs(cssText: string, prefix = TWEAK_PREFIX): TweakVarRef[] {
  const refs: TweakVarRef[] = []
  let from = 0
  while (true) {
    const start = cssText.indexOf('var(', from)
    if (start === -1) break
    let depth = 1
    let comma = -1
    let j = start + 4
    while (j < cssText.length && depth > 0) {
      const ch = cssText[j]
      if (ch === '(') depth++
      else if (ch === ')') depth--
      else if (ch === ',' && depth === 1 && comma === -1) comma = j
      j++
    }
    const end = j - 1
    const name = cssText.slice(start + 4, comma === -1 ? end : comma).trim()
    const fallback = comma === -1 ? '' : cssText.slice(comma + 1, end).trim()
    if (name.startsWith(prefix) && fallback) refs.push({ cssVar: name, fallback })
    from = start + 4
  }
  return refs
}

// Component-local fallbacks (e.g. var(--_btn__size-pad-y)) require target element `scope` rather than :root.
function resolveFallback(fallback: string, depth = 0, scope?: Element): string {
  const fb = fallback.trim()
  if (!fb.startsWith('var(')) return fb
  if (depth > 4 || typeof getComputedStyle === 'undefined') return ''
  let parenDepth = 1
  let comma = -1
  let j = 4
  while (j < fb.length && parenDepth > 0) {
    const ch = fb[j]
    if (ch === '(') parenDepth++
    else if (ch === ')') parenDepth--
    else if (ch === ',' && parenDepth === 1 && comma === -1) comma = j
    j++
  }
  const end = j - 1
  const name = fb.slice(4, comma === -1 ? end : comma).trim()
  const inner = comma === -1 ? '' : fb.slice(comma + 1, end).trim()
  const el = scope ?? document.documentElement
  const computed = getComputedStyle(el).getPropertyValue(name).trim()
  if (computed) return computed
  return inner ? resolveFallback(inner, depth + 1, scope) : ''
}

export function tweakVarToId(cssVar: string, prefix = TWEAK_PREFIX): string {
  return cssVar.slice(prefix.length).replace(/-/g, '.')
}

export function tweakPlacement(
  cssVar: string,
  prefix = TWEAK_PREFIX,
): { group: string; label: string } {
  const parsed = parseTweakVarName(cssVar, prefix)
  if (!parsed) return { group: 'tweak', label: cssVar.slice(prefix.length) }
  return { group: parsed.component, label: knobLabel(parsed.knob) }
}

const TWEAK_SLIDER_MAX_PX = 512
// CSS clamps border-radius at half the short side; clamping 9999px sentinels to 128px preserves pill shape while remaining draggable.
const TWEAK_SENTINEL_CLAMP_PX = 128

function isSliderFriendly(numericValue: number, unit: string): boolean {
  if (unit === 'px' && Math.abs(numericValue) > TWEAK_SLIDER_MAX_PX) return false
  return true
}

export function sliderSpecFor(
  numericValue: number,
  unit: string,
): { min: number; max: number; step: number; initial: number } {
  if (!isSliderFriendly(numericValue, unit)) {
    return { min: 0, max: TWEAK_SENTINEL_CLAMP_PX, step: 1, initial: TWEAK_SENTINEL_CLAMP_PX }
  }
  return { ...heuristicRange(numericValue, unit), initial: numericValue }
}

function collectTweakRefs(rules: CSSRuleList, prefix: string, seen: Map<string, string>): void {
  for (const rule of Array.from(rules)) {
    const nested = (rule as { cssRules?: CSSRuleList }).cssRules
    if (nested && nested.length > 0) collectTweakRefs(nested, prefix, seen)
    const cssText = rule.cssText
    if (!cssText?.includes(`var(${prefix}`)) continue
    for (const ref of parseTweakVarRefs(cssText, prefix)) {
      if (!seen.has(ref.cssVar)) seen.set(ref.cssVar, ref.fallback)
    }
  }
}

/** Unresolved `--_<component>__<knob>` reference scanned from CSSOM. */
export interface RawTweakVar {
  cssVar: string
  fallback: string
}

export function scanRawTweakVars(prefix = TWEAK_PREFIX): RawTweakVar[] {
  if (typeof document === 'undefined' || typeof getComputedStyle === 'undefined') return []
  const seen = new Map<string, string>()
  for (const sheet of Array.from(document.styleSheets)) {
    let rules: CSSRuleList
    try {
      rules = sheet.cssRules
    } catch {
      continue // cross-origin stylesheet
    }
    collectTweakRefs(rules, prefix, seen)
  }
  return [...seen].map(([cssVar, fallback]) => ({ cssVar, fallback }))
}

export function resolveTweakVar(
  raw: RawTweakVar,
  id: string,
  scope?: Element,
  prefix = TWEAK_PREFIX,
): DiscoveredVar | null {
  const resolved = resolveFallback(raw.fallback, 0, scope)
  if (!resolved) return null
  return { ...inferType(raw.cssVar, resolved), id: id || tweakVarToId(raw.cssVar, prefix) }
}

export function scanTweakVars(prefix = TWEAK_PREFIX): DiscoveredVar[] {
  const discovered: DiscoveredVar[] = []
  for (const raw of scanRawTweakVars(prefix)) {
    const info = resolveTweakVar(raw, tweakVarToId(raw.cssVar, prefix), undefined, prefix)
    if (info) discovered.push(info)
  }
  return discovered
}

function isComponentPresent(cssVar: string, prefix: string): boolean {
  if (typeof document === 'undefined') return true
  const parsed = parseTweakVarName(cssVar, prefix)
  if (!parsed) return true
  try {
    return document.querySelector(componentSelector(parsed.component)) !== null
  } catch {
    return true
  }
}

/** Eagerly scan CSSOM `--_<component>__<knob>` variables and bind present components. */
export function autoDiscoverTweaks(
  host: EditorHost,
  owner: Owner | null,
  opts: TweakDiscoverOptions = {},
): Binder[] {
  const prefix = opts.prefix ?? TWEAK_PREFIX
  const semantic = opts.semantic ?? 'tool'
  const skipExisting = opts.skipExisting ?? true
  const orderStart = opts.placementOrderStart ?? 500
  const requirePresence = opts.requirePresence ?? true

  const discovered = scanTweakVars(prefix).filter(
    (d) => !requirePresence || isComponentPresent(d.cssVar, prefix),
  )
  const binders: Binder[] = []

  discovered.forEach((d, index) => {
    if (skipExisting && host.getField(d.id)) return
    const { group, label } = tweakPlacement(d.cssVar, prefix)
    const b = bindDiscoveredVar(host, owner, d, {
      label,
      group,
      semantic,
      order: orderStart + index,
      scope: 'component',
      skipSentinel: true,
    })
    if (b) binders.push(b)
  })

  return binders
}

export const __test__ = {
  scanCssVars,
  inferType,
  cssVarToId,
  heuristicRange,
  parseTweakVarRefs,
  resolveFallback,
  tweakVarToId,
  tweakPlacement,
  isSliderFriendly,
}
