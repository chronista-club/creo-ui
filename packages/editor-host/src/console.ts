import { type Owner, runWithOwner } from 'solid-js'
import { type Binder, type BindOptions, bind } from './binder'
import {
  type BooleanControl,
  boolean as booleanControl,
  type ColorControl,
  color,
  type NumberControl,
  number,
  readonlyText,
  type SelectControl,
  type StringControl,
  select,
  string as stringControl,
} from './control'
import {
  cssVarNumberTarget,
  cssVarTarget,
  editorHostTarget,
  ephemeralTarget,
  localStorageTarget,
  signalTarget,
} from './target'
import type { EditorField, EditorHost, EditorMode, EditorRole, EditorSemantic } from './types'

const VERSION = '0.1.0-dev'

/** Live design REPL API exposed on `window.creoEditor`. */
export interface ConsoleApi {
  readonly host: EditorHost
  readonly version: string

  bind<T>(opts: BindOptions<T>): Binder<T>

  readonly t: {
    cssVar: typeof cssVarTarget
    cssVarNumber: typeof cssVarNumberTarget
    signal: typeof signalTarget
    localStorage: typeof localStorageTarget
    ephemeral: typeof ephemeralTarget
    host: typeof editorHostTarget
  }
  readonly c: {
    number: typeof number
    color: typeof color
    boolean: typeof booleanControl
    select: typeof select
    string: typeof stringControl
    readonlyText: typeof readonlyText
  }

  slider(
    cssVar: string,
    initial: number,
    opts?: Omit<NumberControl, 'kind'> & { label?: string; semantic?: EditorSemantic },
  ): Binder<number>
  picker(
    cssVar: string,
    initial: string,
    opts?: Omit<ColorControl, 'kind'> & { label?: string; semantic?: EditorSemantic },
  ): Binder<string>
  flip(
    id: string,
    initial: boolean,
    opts?: Omit<BooleanControl, 'kind'> & { label?: string; semantic?: EditorSemantic },
  ): Binder<boolean>
  chooser(
    id: string,
    initial: string,
    options: readonly string[],
    opts?: Omit<SelectControl, 'kind' | 'options'> & {
      label?: string
      semantic?: EditorSemantic
    },
  ): Binder<string>
  text(
    id: string,
    initial: string,
    opts?: Omit<StringControl, 'kind'> & { label?: string; semantic?: EditorSemantic },
  ): Binder<string>

  getValue<T>(id: string): T | undefined
  setValue<T>(id: string, value: T): void

  fields(filter?: { semantic?: EditorSemantic; role?: EditorRole }): EditorField[]
  values(): Record<string, unknown>
  describe(id: string): void

  snapshot(): Record<string, unknown>
  restore(snapshot: Record<string, unknown>): void

  readonly mode: {
    enable(): void
    disable(): void
    toggle(): void
    is(): EditorMode
  }

  share(): string
  export(opts?: {
    format?: 'json' | 'yaml' | 'css' | 'css-patch'
    onlyChanged?: boolean
    indent?: number
  }): string
  autoDiscover(opts?: {
    prefixes?: readonly string[]
    semantic?: EditorSemantic
    skipExisting?: boolean
  }): Binder[]
  discoverTweaks(opts?: {
    prefix?: string
    semantic?: EditorSemantic
    skipExisting?: boolean
    requirePresence?: boolean
  }): Binder[]

  help(): void
}

export interface ConsoleApiDeps {
  host: EditorHost
  owner: Owner | null
  exportSnapshot: (
    host: EditorHost,
    opts?: {
      format?: 'json' | 'yaml' | 'css' | 'css-patch'
      onlyChanged?: boolean
      indent?: number
    },
  ) => string
  shareUrl: (host: EditorHost) => string
  autoDiscover: (
    host: EditorHost,
    owner: Owner | null,
    opts?: { prefixes?: readonly string[]; semantic?: EditorSemantic; skipExisting?: boolean },
  ) => Binder[]
  autoDiscoverTweaks: (
    host: EditorHost,
    owner: Owner | null,
    opts?: {
      prefix?: string
      semantic?: EditorSemantic
      skipExisting?: boolean
      requirePresence?: boolean
    },
  ) => Binder[]
}

export function buildConsoleApi(deps: ConsoleApiDeps): ConsoleApi {
  const { host, owner } = deps

  const withOwner = <R>(fn: () => R): R => {
    if (owner) {
      const result = runWithOwner(owner, fn)
      if (result === undefined) {
        throw new Error(
          'creoEditor: provider owner が失効しました。<EditorHostProvider> を mount し直してください。',
        )
      }
      return result as R
    }
    return fn()
  }

  // Console runs outside EditorHostContext; inject `host` explicitly and restore `owner` via runWithOwner for cleanup.
  const boundBind = <T>(opts: BindOptions<T>): Binder<T> => withOwner(() => bind({ ...opts, host }))

  const api: ConsoleApi = {
    host,
    version: VERSION,

    bind<T>(opts: BindOptions<T>): Binder<T> {
      return boundBind(opts)
    },

    t: {
      cssVar: cssVarTarget,
      cssVarNumber: cssVarNumberTarget,
      signal: signalTarget,
      localStorage: localStorageTarget,
      ephemeral: ephemeralTarget,
      host: editorHostTarget,
    },
    c: {
      number,
      color,
      boolean: booleanControl,
      select,
      string: stringControl,
      readonlyText,
    },

    slider(cssVar, initial, opts = {}) {
      const { label, semantic = 'tool', ...controlOpts } = opts
      return boundBind<number>({
        target: cssVarNumberTarget(cssVar, cssVar, initial, controlOpts.unit ?? 'px'),
        control: number({ variant: 'slider', ...controlOpts }),
        placement: { label: label ?? cssVar, semantic },
      })
    },

    picker(cssVar, initial, opts = {}) {
      const { label, semantic = 'tool', ...controlOpts } = opts
      return boundBind<string>({
        target: cssVarTarget(cssVar, cssVar, initial),
        control: color({ variant: 'picker', ...controlOpts }),
        placement: { label: label ?? cssVar, semantic },
      })
    },

    flip(id, initial, opts = {}) {
      const { label, semantic = 'tool', ...controlOpts } = opts
      return boundBind<boolean>({
        target: ephemeralTarget(id, initial),
        control: booleanControl({ variant: 'switch', ...controlOpts }),
        placement: { label: label ?? id, semantic },
      })
    },

    chooser(id, initial, options, opts = {}) {
      const { label, semantic = 'tool', variant } = opts
      return boundBind<string>({
        target: ephemeralTarget(id, initial),
        control: select(options, variant),
        placement: { label: label ?? id, semantic },
      })
    },

    text(id, initial, opts = {}) {
      const { label, semantic = 'tool', ...controlOpts } = opts
      return boundBind<string>({
        target: ephemeralTarget(id, initial),
        control: stringControl(controlOpts.variant),
        placement: { label: label ?? id, semantic },
      })
    },

    getValue<T>(id: string): T | undefined {
      return host.getValue<T>(id)
    },
    setValue<T>(id: string, value: T): void {
      host.setValue<T>(id, value)
    },

    fields(filter) {
      return host.mcp.listFields(filter)
    },
    values() {
      return host.values()
    },
    describe(id) {
      const field = host.getField(id)
      if (!field) {
        console.warn(`[creoEditor] field "${id}" is not registered`)
        return
      }
      const current = host.getValue(id)
      console.log('%c[creoEditor] field', 'font-weight:bold', {
        id: field.id,
        label: field.label,
        type: field.type,
        semantic: field.semantic,
        group: field.group,
        role: field.role,
        persistence: field.persistence,
        initial: field.initial,
        current,
        constraints: field.constraints,
      })
    },

    snapshot() {
      return { ...host.values() }
    },
    restore(snapshot) {
      for (const [id, value] of Object.entries(snapshot)) {
        if (host.getField(id)) host.setValue(id, value)
      }
    },

    mode: {
      enable: () => host.enable(),
      disable: () => host.disable(),
      toggle: () => host.toggle(),
      is: () => host.mode(),
    },

    share() {
      return deps.shareUrl(host)
    },
    export(opts) {
      return deps.exportSnapshot(host, opts)
    },
    autoDiscover(opts) {
      return withOwner(() => deps.autoDiscover(host, owner, opts))
    },
    discoverTweaks(opts) {
      return withOwner(() => deps.autoDiscoverTweaks(host, owner, opts))
    },

    help() {
      const msg = [
        '────────────────────────────────────────────────',
        `creoEditor v${VERSION} — Live design surface`,
        '────────────────────────────────────────────────',
        '',
        '[Sugar]',
        "  creoEditor.slider('--spacing-m', 16, { min: 0, max: 48 })",
        "  creoEditor.picker('--color-brand-primary', '#73e7aa')",
        "  creoEditor.flip('app.show-footer', true)",
        "  creoEditor.chooser('theme.mode', 'mint-dark', ['mint-dark', 'sora-dark', ...])",
        "  creoEditor.text('user.name', 'Mako')",
        '',
        '[Full form]',
        '  creoEditor.bind({ target: t.cssVarNumber(...), control: c.number(...), placement: {...} })',
        '',
        '[Inspection]',
        '  creoEditor.fields()              // 全 field list',
        '  creoEditor.values()              // 現 snapshot',
        "  creoEditor.describe('foo.bar')   // field meta + current value",
        '',
        '[Snapshot / Restore (safe experiment)]',
        '  const s = creoEditor.snapshot()',
        '  // ... いろいろ試す ...',
        '  creoEditor.restore(s)            // 元に戻す',
        '',
        '[Mode control]',
        '  creoEditor.mode.enable() / disable() / toggle() / is()',
        '',
        '[Share / Export / AutoDiscover]',
        '  creoEditor.share()                          // URL に #creo=... を付与',
        "  creoEditor.export({ format: 'css-patch' })  // 差分 CSS 返却",
        '  creoEditor.autoDiscover()                    // 既知 CSS var を自動 bind',
        '  creoEditor.discoverTweaks()                  // --_component-knob を自動 bind (F2b)',
        '',
        '────────────────────────────────────────────────',
      ].join('\n')
      console.log(msg)
    },
  }

  return api
}

export function installConsoleApi(api: ConsoleApi, name = 'creoEditor'): () => void {
  if (typeof window === 'undefined') return () => {}
  // biome-ignore lint/suspicious/noExplicitAny: window への dynamic property 設定
  const w = window as any
  if (w[name] !== undefined) {
    console.warn(
      `[creoEditor] window.${name} は既に存在します。EditorHostProvider が複数マウントされている可能性。新しい API で上書きします。`,
    )
  }
  w[name] = api
  return () => {
    if (w[name] === api) delete w[name]
  }
}
