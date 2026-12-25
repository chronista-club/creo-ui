import type { JSX } from '@solidjs/web'
import {
  createContext,
  createEffect,
  createSignal,
  getOwner,
  onCleanup,
  onSettled,
  type ParentProps,
  useContext,
} from 'solid-js'
import { autoDiscover, autoDiscoverTweaks } from './auto-discover'
import { BRAND_COLOR_VARS, createOklchColorControl, SURFACE_COLOR_VARS } from './brand-color'
import { type ComponentFieldResolver, createComponentFieldResolver } from './component-fields'
import { componentDisplayName } from './component-id'
import type { ComponentTreeNode } from './component-tree'
import { buildConsoleApi, installConsoleApi } from './console'
import { installCrossTabSync } from './cross-tab'
import { exportSnapshot } from './export'
import { createEditorHost } from './host'
import { installLink, toLinkTree } from './link'
import { installSelectionHandlers } from './selection'
import { installShortcut } from './shortcut'
import type { EditorField, EditorHost, EditorHostConfig } from './types'
import { installUrlSync, shareUrl } from './url-sync'

const EditorHostContext = createContext<EditorHost | null>(null)

const PickingContext = createContext<{
  active: () => boolean
  toggle: () => void
  cancel: () => boolean
} | null>(null)

/**
 * Element-picking mode state and controls; captures page clicks only while `active()` is true
 * and auto-exits after one selection. Throws outside `<EditorHostProvider>`.
 */
export function useEditorPicking() {
  const context = useContext(PickingContext)
  if (!context) throw new Error('useEditorPicking() must be called within <EditorHostProvider>')
  return context
}

const ComponentResolverContext = createContext<ComponentFieldResolver | null>(null)

/** Returns the component field resolver (undefined when `discoverComponents: false` or outside provider). */
export function useComponentResolver(): ComponentFieldResolver | undefined {
  return useContext(ComponentResolverContext) ?? undefined
}

function isLocalhostDev(): boolean {
  if (typeof location === 'undefined') return false
  return ['localhost', '127.0.0.1', '[::1]'].includes(location.hostname)
}

function findTreeNode(nodes: readonly ComponentTreeNode[], key: string): ComponentTreeNode | null {
  for (const node of nodes) {
    if (node.key === key) return node
    const child = findTreeNode(node.children, key)
    if (child) return child
  }
  return null
}

export interface EditorHostProviderProps {
  config?: EditorHostConfig
  /** Pre-created host instance (overrides `config` when provided). */
  host?: EditorHost
}

/** Provides EditorHost context, registers built-in global token fields, and installs host integrations. */
export function EditorHostProvider(props: ParentProps<EditorHostProviderProps>): JSX.Element {
  const host = props.host ?? createEditorHost(props.config ?? {})
  let isPicking = false
  const [picking, setPicking] = createSignal(false)
  const pickingListeners = new Set<(active: boolean) => void>()

  const applyPicking = (next: boolean): void => {
    if (isPicking === next) return
    if (next) host.clearSelection()
    host.setHover(null)
    isPicking = next
    setPicking(next)
    for (const cb of pickingListeners) cb(next)
  }

  const cancelPicking = (): boolean => {
    const wasPicking = isPicking
    applyPicking(false)
    return wasPicking
  }

  const activePicking = (): boolean => {
    picking()
    return isPicking
  }

  const pickingContext = {
    active: activePicking,
    cancel: cancelPicking,
    toggle: () => applyPicking(!isPicking),
  }

  createEffect(
    () => host.mode(),
    (m) => {
      if (m === 'off') cancelPicking()
    },
  )

  const ownerAtSetup = getOwner()

  const selectionRoot = (): Element | null => {
    if (typeof document === 'undefined') return null
    const cfg = props.config?.selectionRoot
    if (!cfg) return document.body
    if (typeof cfg === 'string') return document.querySelector(cfg)
    return cfg()
  }

  const resolver =
    props.config?.discoverComponents === false
      ? undefined
      : createComponentFieldResolver({ host, owner: ownerAtSetup, root: selectionRoot })

  const varApplyUnlessDefault =
    (cssVar: string, format: (v: number) => string, ssotDefault: number) =>
    (v: number): void => {
      if (typeof document === 'undefined') return
      const style = document.documentElement.style
      if (v === ssotDefault) style.removeProperty(cssVar)
      else style.setProperty(cssVar, format(v))
    }
  const typographyPx = (v: number): string => `calc(${v}px * var(--typography-scale, 1))`
  const radiusPx = (v: number): string => `calc(${v}px * var(--radius-scale, 1))`
  const plainPx = (v: number): string => `${v}px`
  const brandColor = createOklchColorControl(BRAND_COLOR_VARS, '--color-brand-primary')
  const surfaceColor = createOklchColorControl(SURFACE_COLOR_VARS, '--color-surface-surface')

  const SIZE_LADDER = [
    ['xs', 12],
    ['s', 14],
    ['m', 16],
    ['l', 18],
    ['xl', 20],
  ] as const
  const RADIUS_LADDER = [
    ['xs', 4],
    ['s', 8],
    ['m', 12],
    ['l', 20],
    ['xl', 28],
  ] as const
  const surfaceTokenInitial = (cssVar: string): string =>
    typeof document === 'undefined'
      ? ''
      : getComputedStyle(document.documentElement).getPropertyValue(cssVar).trim()
  const surfaceTokenFields: EditorField[] = SURFACE_COLOR_VARS.map((cssVar, i): EditorField => {
    const initial = surfaceTokenInitial(cssVar)
    return {
      id: cssVar.replace(/^--/, '').replace(/-/g, '.'),
      label: cssVar.replace('--color-surface-', ''),
      type: 'color',
      semantic: 'global',
      scope: 'token',
      group: 'Surface',
      order: 40 + i,
      initial,
      role: 'user',
      persistence: 'localStorage',
      apply: (v: string) => {
        if (typeof document === 'undefined') return
        const style = document.documentElement.style
        if (!v || v === initial) style.removeProperty(cssVar)
        else style.setProperty(cssVar, v)
      },
    }
  })

  const frameworkFields: EditorField[] = [
    {
      id: 'typography.scale',
      label: 'Typography scale',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      order: 0,
      initial: 1,
      constraints: { min: 0.8, max: 1.2, step: 0.01 },
      role: 'user',
      persistence: 'localStorage',
      cssVar: '--typography-scale',
      group: 'Global',
    },
    {
      id: 'radius.scale',
      label: 'Radius scale',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      order: 1,
      initial: 1,
      constraints: { min: 0, max: 1.5, step: 0.05 },
      role: 'user',
      persistence: 'localStorage',
      cssVar: '--radius-scale',
      group: 'Global',
    },
    ...SIZE_LADDER.map(
      ([tier, px], i): EditorField => ({
        id: `typography.size.${tier}`,
        label: `size.${tier}`,
        type: 'number',
        semantic: 'global',
        scope: 'token',
        group: 'Global',
        order: 10 + i,
        initial: px,
        constraints: { min: 8, max: 32, step: 0.5, unit: 'px' },
        role: 'user',
        persistence: 'localStorage',
        apply: varApplyUnlessDefault(`--typography-size-${tier}`, typographyPx, px),
      }),
    ),
    ...RADIUS_LADDER.map(
      ([tier, px], i): EditorField => ({
        id: `radius.${tier}`,
        label: `radius.${tier}`,
        type: 'number',
        semantic: 'global',
        scope: 'token',
        group: 'Global',
        order: 15 + i,
        initial: px,
        constraints: { min: 0, max: 48, step: 1, unit: 'px' },
        role: 'user',
        persistence: 'localStorage',
        apply: varApplyUnlessDefault(`--radius-${tier}`, radiusPx, px),
      }),
    ),
    {
      id: 'color.brand.hue',
      label: 'Brand hue',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      group: 'Global',
      order: 20,
      initial: brandColor.baseHue,
      constraints: { min: 0, max: 360, step: 1, unit: '°' },
      role: 'user',
      persistence: 'localStorage',
      apply: (v) => brandColor.setHue(v),
    },
    {
      id: 'color.brand.chroma',
      label: 'Brand chroma ×',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      group: 'Global',
      order: 21,
      initial: 1,
      constraints: { min: 0, max: 2, step: 0.05 },
      role: 'user',
      persistence: 'localStorage',
      apply: (v) => brandColor.setChromaScale(v),
    },
    {
      id: 'color.surface.hue',
      label: 'Surface hue',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      group: 'Global',
      order: 22,
      initial: surfaceColor.baseHue,
      constraints: { min: 0, max: 360, step: 1, unit: '°' },
      role: 'user',
      persistence: 'localStorage',
      apply: (v) => surfaceColor.setHue(v),
    },
    {
      id: 'color.surface.chroma',
      label: 'Surface chroma ×',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      group: 'Global',
      order: 23,
      initial: 1,
      constraints: { min: 0, max: 3, step: 0.05 },
      role: 'user',
      persistence: 'localStorage',
      apply: (v) => surfaceColor.setChromaScale(v),
    },
    {
      id: 'layout.gap.sibling',
      label: 'layout.gap.sibling',
      type: 'number',
      semantic: 'global',
      scope: 'token',
      group: 'Global',
      order: 30,
      initial: 16,
      constraints: { min: 0, max: 48, step: 0.5, unit: 'px' },
      role: 'user',
      persistence: 'localStorage',
      apply: varApplyUnlessDefault('--layout-gap-sibling', plainPx, 16),
    },
  ]
  const unregisterFramework = host.register([...frameworkFields, ...surfaceTokenFields])
  onCleanup(unregisterFramework)

  onSettled(() => {
    const owner = ownerAtSetup
    const uninstallers: Array<() => void> = []

    uninstallers.push(installShortcut({ host, shortcut: props.config?.shortcut, cancelPicking }))
    uninstallers.push(
      installSelectionHandlers({
        host,
        resolver,
        root: selectionRoot,
        enabled: picking,
        onSelected: cancelPicking,
      }),
    )

    if (props.config?.urlSync) {
      uninstallers.push(installUrlSync(host, props.config.urlSync))
    }

    if (props.config?.discoverTweaks) {
      try {
        autoDiscoverTweaks(host, owner)
      } catch (e) {
        console.warn('[editor-host] discoverTweaks failed:', e)
      }
    }

    if (props.config?.crossTab) {
      uninstallers.push(
        installCrossTabSync(host, {
          namespace: props.config.localStorageNamespace,
          channel: props.config.crossTabChannel,
        }),
      )
    }

    if (props.config?.link) {
      const baseOptions = props.config.link === true ? {} : props.config.link
      uninstallers.push(
        installLink(host, {
          ...baseOptions,
          picking: baseOptions.picking ?? {
            active: activePicking,
            set: applyPicking,
            subscribe: (cb) => {
              pickingListeners.add(cb)
              return () => pickingListeners.delete(cb)
            },
          },
          tree:
            baseOptions.tree ??
            (resolver
              ? {
                  snapshot: () => toLinkTree(resolver.tree()),
                  select: (id) => {
                    const node = findTreeNode(resolver.tree(), id)
                    if (!node) return
                    const fieldIds = resolver.register(resolver.match(node.element), node.element)
                    host.select({
                      targetId: componentDisplayName(node.componentId),
                      componentId: node.componentId,
                      fieldIds,
                      element: node.element,
                      rect: node.element.getBoundingClientRect(),
                    })
                    node.element.scrollIntoView?.({ block: 'center', behavior: 'smooth' })
                  },
                }
              : undefined),
        }),
      )
    }

    const exposeConsole = props.config?.exposeConsole ?? isLocalhostDev()
    if (exposeConsole) {
      const api = buildConsoleApi({
        host,
        owner,
        exportSnapshot,
        shareUrl: (h) => shareUrl(h, props.config?.urlSync),
        autoDiscover: (h, o, opts) => autoDiscover(h, o, opts),
        autoDiscoverTweaks: (h, o, opts) => autoDiscoverTweaks(h, o, opts),
      })
      const consoleName = props.config?.consoleName ?? 'creoEditor'
      uninstallers.push(installConsoleApi(api, consoleName))
    }

    return () => {
      for (const un of uninstallers.reverse()) un()
    }
  })

  return EditorHostContext({
    value: host,
    get children() {
      return ComponentResolverContext({
        value: resolver ?? null,
        get children() {
          return PickingContext({
            value: pickingContext,
            get children() {
              return props.children
            },
          })
        },
      })
    },
  })
}

/** Returns the current EditorHost. Throws if called outside `<EditorHostProvider>`. */
export function useEditorHost(): EditorHost {
  const host = useContext(EditorHostContext)
  if (!host) {
    throw new Error(
      'useEditorHost() must be called within <EditorHostProvider>. ' +
        'Wrap your app with <EditorHostProvider>...</EditorHostProvider>.',
    )
  }
  return host
}
