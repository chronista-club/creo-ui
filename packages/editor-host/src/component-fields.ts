import type { Owner } from 'solid-js'
import {
  bindDiscoveredVar,
  type RawTweakVar,
  resolveTweakVar,
  scanRawTweakVars,
} from './auto-discover'
import {
  componentClassIdsOf,
  componentDisplayName,
  componentIdOfElement,
  componentSelector,
  knobLabel,
  parseTweakVarName,
} from './component-id'
import { buildComponentTree, type ComponentTreeNode } from './component-tree'
import type { EditorHost, EditorSemantic } from './types'

export interface ComponentKnob {
  readonly id: string
  readonly cssVar: string
  readonly component: string
  readonly label: string
  readonly source: RawTweakVar
}

export interface KnobIndex {
  readonly byComponent: Map<string, ComponentKnob[]>
  readonly all: ComponentKnob[]
}

export interface ComponentEntry {
  readonly id: string
  readonly label: string
  readonly knobCount: number
  readonly present: boolean
}

export interface ComponentSelection {
  readonly componentId: string
  readonly fieldIds: string[]
  readonly element: Element | null
}

export interface ComponentFieldResolverOptions {
  host: EditorHost
  /** SolidJS owner used to preserve reactive cleanup scope on lazy registration. */
  owner: Owner | null
  /** Discovery scope root (defaults to `document.body`; returning `null` fails closed). */
  root?: () => Element | null
  prefix?: string
  semantic?: EditorSemantic
  orderStart?: number
}

export interface ComponentFieldResolver {
  tree(): ComponentTreeNode[]
  /** List indexed components (`presentOnly` defaults to `true`). */
  components(opts?: { presentOnly?: boolean }): ComponentEntry[]
  selectComponent(id: string): ComponentSelection | null
  match(el: Element): ComponentKnob[]
  register(knobs: readonly ComponentKnob[], scope?: Element): string[]
  componentIdOf(el: Element): string | null
  warm(): void
  knobs(): readonly ComponentKnob[]
}

function knobFieldId(component: string, knob: string): string {
  return `${component}.${knob}`.replace(/-/g, '.')
}

export function toComponentKnobs(
  discovered: readonly RawTweakVar[],
  prefix = '--_',
): ComponentKnob[] {
  const knobs: ComponentKnob[] = []
  for (const d of discovered) {
    const parsed = parseTweakVarName(d.cssVar, prefix)
    if (!parsed) continue
    knobs.push({
      id: knobFieldId(parsed.component, parsed.knob),
      cssVar: d.cssVar,
      component: parsed.component,
      label: knobLabel(parsed.knob),
      source: d,
    })
  }
  return knobs
}

export function buildKnobIndex(knobs: readonly ComponentKnob[]): KnobIndex {
  const byComponent = new Map<string, ComponentKnob[]>()
  for (const knob of knobs) {
    const list = byComponent.get(knob.component)
    if (list) list.push(knob)
    else byComponent.set(knob.component, [knob])
  }
  return { byComponent, all: [...knobs] }
}

export function matchKnobs(el: Element, index: KnobIndex): ComponentKnob[] {
  const out: ComponentKnob[] = []
  for (const id of componentClassIdsOf(el)) {
    const list = index.byComponent.get(id)
    if (list) out.push(...list)
  }
  return out
}

/** Create a lazy CSSOM `--_<component>__<knob>` field resolver indexed by `.creo-<component>` class IDs. */
export function createComponentFieldResolver(
  opts: ComponentFieldResolverOptions,
): ComponentFieldResolver {
  const { host, owner } = opts
  const prefix = opts.prefix ?? '--_'
  const semantic = opts.semantic ?? 'tool'
  const orderStart = opts.orderStart ?? 500

  let index: KnobIndex | null = null
  let indexedSheetCount = -1
  const registered = new Set<string>()

  const sheetCount = (): number =>
    typeof document === 'undefined' ? 0 : document.styleSheets.length

  function ensureIndex(): KnobIndex {
    const count = sheetCount()
    // Rebuild index when stylesheets change (HMR / lazy CSS import).
    if (index && indexedSheetCount === count) return index
    try {
      index = buildKnobIndex(toComponentKnobs(scanRawTweakVars(prefix), prefix))
    } catch (e) {
      console.warn('[editor-host] component field scan failed:', e)
      index = { byComponent: new Map(), all: [] }
    }
    indexedSheetCount = count
    return index
  }

  function scopeRoot(): Element | null {
    if (typeof document === 'undefined') return null
    return opts.root ? opts.root() : document.body
  }

  function findRepresentative(componentId: string): Element | null {
    const root = scopeRoot()
    if (!root) return null
    try {
      return root.querySelector(componentSelector(componentId))
    } catch {
      return null
    }
  }

  function components(opts?: { presentOnly?: boolean }): ComponentEntry[] {
    const presentOnly = opts?.presentOnly ?? true
    const entries: ComponentEntry[] = []
    for (const [id, knobs] of ensureIndex().byComponent) {
      const present = findRepresentative(id) !== null
      if (presentOnly && !present) continue
      entries.push({ id, label: componentDisplayName(id), knobCount: knobs.length, present })
    }
    return entries.sort((a, b) => a.id.localeCompare(b.id))
  }

  // Resolve fallbacks against target `scope` so component-local vars (e.g. --_btn__size-pad-y) succeed.
  function register(knobs: readonly ComponentKnob[], scope?: Element): string[] {
    const ids: string[] = []
    const { all } = ensureIndex()
    for (const knob of knobs) {
      if (registered.has(knob.id)) {
        if (host.getField(knob.id)) ids.push(knob.id)
        continue
      }
      registered.add(knob.id)
      if (host.getField(knob.id)) {
        ids.push(knob.id)
        continue
      }
      const resolved = resolveTweakVar(knob.source, knob.id, scope, prefix)
      if (!resolved) continue
      const binder = bindDiscoveredVar(host, owner, resolved, {
        label: knob.label,
        group: knob.component,
        semantic,
        order: orderStart + all.indexOf(knob),
        scope: 'component',
        skipSentinel: true,
      })
      if (binder) ids.push(knob.id)
    }
    return ids
  }

  function selectComponent(id: string): ComponentSelection | null {
    const knobs = ensureIndex().byComponent.get(id)
    if (!knobs || knobs.length === 0) return null
    const element = findRepresentative(id)
    return { componentId: id, fieldIds: register(knobs, element ?? undefined), element }
  }

  return {
    tree: () => {
      const root = scopeRoot()
      if (!root) return []
      return buildComponentTree(root, ensureIndex())
    },
    components,
    selectComponent,
    match: (el) => matchKnobs(el, ensureIndex()),
    register,
    componentIdOf: componentIdOfElement,
    warm: () => {
      ensureIndex()
    },
    knobs: () => ensureIndex().all,
  }
}
