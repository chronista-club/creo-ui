// Injects `.creo-<id>` rules; replaces full expressions (detaching density/scale `calc()` on overridden properties).
import type { Accessor } from 'solid-js'
import { createSignal } from 'solid-js'
import { componentSelector } from './component-id'

export interface ClassDeclaration {
  readonly property: string
  readonly value: string
}

export function parseDeclarations(cssText: string): ClassDeclaration[] {
  const out: ClassDeclaration[] = []
  let depth = 0
  let quote: string | null = null
  let start = 0

  const push = (chunk: string): void => {
    const s = chunk.trim()
    if (!s) return
    let colon = -1
    let d = 0
    for (let i = 0; i < s.length; i++) {
      const ch = s[i]
      if (ch === '(') d++
      else if (ch === ')') d--
      else if (ch === ':' && d === 0) {
        colon = i
        break
      }
    }
    if (colon <= 0) return
    const property = s.slice(0, colon).trim()
    const value = s.slice(colon + 1).trim()
    if (!property || !value) return
    if (property.startsWith('--')) return
    out.push({ property, value })
  }

  for (let i = 0; i < cssText.length; i++) {
    const ch = cssText[i]
    if (quote) {
      if (ch === quote && cssText[i - 1] !== '\\') quote = null
      continue
    }
    if (ch === '"' || ch === "'") quote = ch
    else if (ch === '(') depth++
    else if (ch === ')') depth--
    else if (ch === ';' && depth === 0) {
      push(cssText.slice(start, i))
      start = i + 1
    }
  }
  push(cssText.slice(start))
  return out
}

export function renderOverridesCss(
  overrides: Readonly<Record<string, Readonly<Record<string, string>>>>,
): string {
  const blocks: string[] = []
  for (const [componentId, props] of Object.entries(overrides)) {
    const entries = Object.entries(props)
    if (entries.length === 0) continue
    const body = entries.map(([p, v]) => `  ${p}: ${v};`).join('\n')
    blocks.push(`${componentSelector(componentId)} {\n${body}\n}`)
  }
  return blocks.join('\n\n')
}

export function readClassDeclarations(componentId: string): ClassDeclaration[] {
  if (typeof document === 'undefined') return []
  const selector = componentSelector(componentId)
  const merged = new Map<string, string>()

  const visit = (rules: CSSRuleList): void => {
    for (const rule of Array.from(rules)) {
      const nested = (rule as { cssRules?: CSSRuleList }).cssRules
      if (nested && nested.length > 0) visit(nested)
      const selectorText = (rule as CSSStyleRule).selectorText
      if (!selectorText) continue
      const isBase = selectorText.split(',').some((p) => p.trim() === selector)
      if (!isBase) continue
      const style = (rule as CSSStyleRule).style
      if (!style) continue
      for (const d of parseDeclarations(style.cssText)) merged.set(d.property, d.value)
    }
  }

  for (const sheet of Array.from(document.styleSheets)) {
    try {
      visit(sheet.cssRules)
    } catch {
      // cross-origin stylesheet
    }
  }
  return [...merged.entries()].map(([property, value]) => ({ property, value }))
}

export interface ClassOverrides {
  readonly overrides: Accessor<Record<string, Record<string, string>>>
  set(componentId: string, property: string, value: string): void
  remove(componentId: string, property: string): void
  cssFor(componentId: string): string
  dispose(): void
}

export function createClassOverrides(): ClassOverrides {
  const [overrides, setOverrides] = createSignal<Record<string, Record<string, string>>>({})
  let sheet: HTMLStyleElement | null = null

  const applyToSheet = (next: Record<string, Record<string, string>>): void => {
    if (typeof document === 'undefined') return
    if (!sheet) {
      sheet = document.createElement('style')
      sheet.setAttribute('data-editor-overrides', '')
      document.head.appendChild(sheet)
    }
    sheet.textContent = renderOverridesCss(next)
  }

  return {
    overrides,
    set(componentId, property, value) {
      const next = { ...overrides() }
      next[componentId] = { ...next[componentId], [property]: value }
      setOverrides(next)
      applyToSheet(next)
    },
    remove(componentId, property) {
      const next = { ...overrides() }
      if (!next[componentId]) return
      const { [property]: _removed, ...rest } = next[componentId]
      next[componentId] = rest
      setOverrides(next)
      applyToSheet(next)
    },
    cssFor(componentId) {
      const props = overrides()[componentId]
      if (!props || Object.keys(props).length === 0) return ''
      return renderOverridesCss({ [componentId]: props })
    },
    dispose() {
      sheet?.remove()
      sheet = null
      setOverrides({})
    },
  }
}
