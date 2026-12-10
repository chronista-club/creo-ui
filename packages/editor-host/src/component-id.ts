// `--_<component>__<knob>` maps 1:1 to `.creo-<component>` (enforced by check-tweak-vars.mjs).
export const COMPONENT_CLASS_PREFIX = 'creo-'
export const TWEAK_SEPARATOR = '__'

function stripModifier(name: string): string {
  const i = name.indexOf('--')
  return i === -1 ? name : name.slice(0, i)
}

export function componentClassIdsOf(el: Element): string[] {
  const list = el.classList
  if (!list) return []
  const ids = new Set<string>()
  for (const cls of Array.from(list)) {
    if (!cls.startsWith(COMPONENT_CLASS_PREFIX)) continue
    const name = stripModifier(cls.slice(COMPONENT_CLASS_PREFIX.length))
    if (name) ids.add(name)
  }
  return [...ids]
}

export function componentIdOfElement(el: Element): string | null {
  const ids = componentClassIdsOf(el)
  if (ids.length === 0) return null
  return ids.sort((a, b) => a.length - b.length || a.localeCompare(b))[0]
}

export function componentSelector(componentId: string): string {
  return `.${COMPONENT_CLASS_PREFIX}${componentId}`
}

export function componentDisplayName(componentId: string): string {
  return componentSelector(componentId)
}

export interface TweakVarName {
  component: string
  knob: string
}

export function parseTweakVarName(cssVar: string, prefix = '--_'): TweakVarName | null {
  if (!cssVar.startsWith(prefix)) return null
  const body = cssVar.slice(prefix.length)
  const parts = body.split(TWEAK_SEPARATOR)
  if (parts.length !== 2) return null
  const [component, knob] = parts
  if (!component || !knob) return null
  return { component, knob }
}

export function knobLabel(knob: string): string {
  return knob
    .split('-')
    .filter(Boolean)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(' ')
}

export const __test__ = { stripModifier }
