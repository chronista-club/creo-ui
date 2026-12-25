import { afterEach, describe, expect, test } from 'bun:test'
import { createRoot, createSignal, flush } from 'solid-js'
import { bind } from './binder'
import { number, select } from './control'
import { exportSnapshot } from './export'
import { createEditorHost } from './host'
import { installLink, type LinkTransport } from './link'
import { ephemeralTarget, localStorageTarget, signalTarget, type Target } from './target'
import type { EditorField, EditorIssue } from './types'

function makeField(overrides: Partial<EditorField<number>> = {}): EditorField<number> {
  return {
    id: 'shared.width',
    label: 'Width',
    type: 'number',
    semantic: 'tool',
    scope: 'instance',
    group: 'layout',
    order: 1,
    role: 'user',
    initial: 100,
    constraints: { min: 20, max: 400, step: 1, unit: 'px' },
    ...overrides,
  }
}

const originalLocalStorage = globalThis.localStorage

afterEach(() => {
  Object.defineProperty(globalThis, 'localStorage', {
    value: originalLocalStorage,
    configurable: true,
    writable: true,
  })
})

function installMockStorage(options?: { throwOnGet?: boolean; throwOnSet?: boolean }) {
  const store = new Map<string, string>()
  const mock = {
    getItem(k: string) {
      if (options?.throwOnGet) throw new Error('SecurityError: storage disabled')
      return store.get(k) ?? null
    },
    setItem(k: string, v: string) {
      if (options?.throwOnSet) throw new Error('QuotaExceededError')
      store.set(k, v)
    },
    removeItem(k: string) {
      store.delete(k)
    },
    clear() {
      store.clear()
    },
    key(i: number) {
      return Array.from(store.keys())[i] ?? null
    },
    get length() {
      return store.size
    },
  } as Storage
  Object.defineProperty(globalThis, 'localStorage', {
    value: mock,
    configurable: true,
    writable: true,
  })
  return store
}

describe('R03: Field ownership & multi-owner lifetime', () => {
  test('複数 owner の共有登録で片方が unmount しても生存 owner の登録と apply 購読が維持される', () => {
    const host = createEditorHost()
    const appliedA: number[] = []
    const appliedB: number[] = []

    const releaseA = host.register([makeField({ apply: (v) => appliedA.push(v) })])
    expect(appliedA).toEqual([100])

    host.setValue('shared.width', 180)
    expect(appliedA).toEqual([100, 180])

    // 2 つ目の互換 owner が後から mount すると現在の authoritative 値 (180) を即時受け取る
    const releaseB = host.register([makeField({ initial: 120, apply: (v) => appliedB.push(v) })])
    expect(host.fields()).toHaveLength(1)
    expect(appliedB).toEqual([180])
    expect(appliedA).toEqual([100, 180])

    // Owner A が unmount しても field は残存し、Owner B への apply 配信は継続する
    releaseA()
    expect(host.fields()).toHaveLength(1)
    host.setValue('shared.width', 240)
    expect(appliedA).toEqual([100, 180])
    expect(appliedB).toEqual([180, 240])

    // 最後の Owner B が unmount した時点で初めて fields から外れ、値は保持される
    releaseB()
    expect(host.fields()).toHaveLength(0)
    expect(host.getValue<number>('shared.width')).toBe(240)
  })

  test('古い cleanup の再呼び出しは冪等で再 mount 後の新 owner を剥がさず、undefined を含む retain 値も復元する', () => {
    const host = createEditorHost()
    const appliedC: Array<unknown> = []

    const staleRelease = host.register([
      {
        id: 'optional.token',
        label: 'Optional',
        type: 'trigger',
        semantic: 'tool',
        initial: undefined,
      },
    ])
    host.setValue('optional.token', undefined)
    staleRelease()
    expect(host.fields()).toHaveLength(0)

    // 再 mount
    const releaseC = host.register([
      {
        id: 'optional.token',
        label: 'Optional',
        type: 'trigger',
        semantic: 'tool',
        initial: 'fallback-should-not-win',
        apply: (v) => appliedC.push(v),
      },
    ])
    // 古い cleanup を何度呼んでも新 owner は剥がれない
    staleRelease()
    staleRelease()
    expect(host.fields()).toHaveLength(1)
    // retain されていた明示 `undefined` が新 owner の apply に適用される
    expect(appliedC).toEqual([undefined])

    releaseC()
    expect(host.fields()).toHaveLength(0)
  })

  test('非互換な定義はバッチ全体を atomic に throw 拒否する', () => {
    const host = createEditorHost()
    host.register([makeField()])

    const conflictCases: Array<Partial<EditorField<number>>> = [
      { type: 'string' as unknown as 'number' },
      { constraints: { min: 0, max: 999, step: 1, unit: 'px' } },
      { cssVar: '--other-var' },
      { persistence: 'localStorage' },
      { semantic: 'global' },
      { scope: 'token' },
      { label: 'Different Label' },
      { group: 'other-group' },
      { role: 'agent' },
      { order: 99 },
    ]

    for (const diff of conflictCases) {
      expect(() => host.register([makeField({ id: 'valid.new.field' }), makeField(diff)])).toThrow(
        /Incompatible field definition/,
      )
      // バッチ全体が atomic に拒否され、先行の valid.new.field も混入しない
      expect(host.getField('valid.new.field')).toBeUndefined()
    }
  })
})

describe('R05: Unified Target / Binder / Host bidirectional sync', () => {
  test('signalTarget + bind() で App → Host/Link/Export と Host/Link → App が二重通知・循環なしに一致する', () => {
    const host = createEditorHost()
    const sent: Array<Record<string, unknown>> = []
    let onMsg: ((text: string) => void) | null = null
    const transport: LinkTransport = {
      send: (text) => sent.push(JSON.parse(text)),
      onOpen: () => () => {},
      onMessage: (cb) => {
        onMsg = cb
        return () => {
          onMsg = null
        }
      },
      isOpen: () => true,
      close: () => {},
    }
    const uninstallLink = installLink(host, { transport, app: 'test-app', surface: 's1' })

    const [count, setCount] = createSignal(10)
    const anyChanges: Array<[string, unknown]> = []
    host.onAnyChange((id, v) => anyChanges.push([id, v]))

    let bound!: ReturnType<typeof bind<number>>
    const dispose = createRoot((d) => {
      bound = bind({
        host,
        target: signalTarget('counter.val', count, setCount),
        control: number({ min: 0, max: 100 }),
        placement: { label: 'Counter', semantic: 'tool' },
      })
      return d
    })
    flush()
    sent.length = 0
    anyChanges.length = 0

    // 1) App 側が直接 signal を 10 → 25 に変更 → Host / Binder / Link / Export すべて 25 に 1 回だけ同期
    setCount(25)
    flush()
    expect(bound()).toBe(25)
    expect(host.getValue<number>('counter.val')).toBe(25)
    expect(JSON.parse(exportSnapshot(host, { format: 'json' }))['counter.val']).toBe(25)
    expect(anyChanges).toEqual([['counter.val', 25]])
    expect(sent).toEqual([{ t: 'set', id: 'counter.val', value: 25 }])

    // 2) Link (Inspector / ROTO) 側から 40 を受信 → App signal / Binder / Host が 40 になり、Link への echo はゼロ
    sent.length = 0
    anyChanges.length = 0
    onMsg?.(JSON.stringify({ t: 'set', id: 'counter.val', value: 40 }))
    flush()
    expect(count()).toBe(40)
    expect(bound()).toBe(40)
    expect(host.getValue<number>('counter.val')).toBe(40)
    expect(anyChanges).toEqual([['counter.val', 40]])
    expect(sent).toEqual([])

    // 3) App 側が上限超過 (150) を signal に書いた場合、Host が 100 にクランプして signal 側も 100 に収束
    setCount(150)
    flush()
    expect(host.getValue<number>('counter.val')).toBe(100)
    expect(bound()).toBe(100)
    expect(count()).toBe(100)

    // 4) Unmount 後は signal を変えても Host へ漏れない
    dispose()
    anyChanges.length = 0
    setCount(55)
    flush()
    expect(anyChanges).toEqual([])
    uninstallLink()
  })

  test('ephemeralTarget の外部更新も bind() 経由で Host 値へ一貫コミットされる', () => {
    const host = createEditorHost()
    const target = ephemeralTarget('mode.tab', 'overview')
    const dispose = createRoot((d) => {
      bind({
        host,
        target,
        control: select(['overview', 'tokens', 'api']),
        placement: { label: 'Tab', semantic: 'tool' },
      })
      return d
    })

    target.set('tokens')
    expect(host.getValue<string>('mode.tab')).toBe('tokens')
    dispose()
  })
})

describe('R06: Validation, clamping, restore safety, and observable target/storage failures', () => {
  test('setValue は範囲外数値をクランプし、不正型や未許可 select 選択肢を拒否して issue を通知する', () => {
    const issues: EditorIssue[] = []
    const host = createEditorHost({ onIssue: (i) => issues.push(i) })

    host.register([
      makeField({ id: 'num', initial: 50, constraints: { min: 10, max: 80 } }),
      {
        id: 'theme',
        label: 'Theme',
        type: 'select',
        semantic: 'global',
        initial: 'mint',
        constraints: { options: ['mint', 'sora', 'tale'] },
      },
    ])

    const clampedRes = host.setValue('num', 200)
    expect(clampedRes.ok).toBe(true)
    expect(clampedRes.clamped).toBe(true)
    expect(clampedRes.value).toBe(80)
    expect(host.getValue<number>('num')).toBe(80)
    expect(issues[issues.length - 1]?.kind).toBe('clamped-value')

    const badNum = host.setValue('num', Number.NaN)
    expect(badNum.ok).toBe(false)
    expect(host.getValue<number>('num')).toBe(80)
    expect(badNum.error?.kind).toBe('invalid-value')

    const badOpt = host.setValue('theme', 'non-existent')
    expect(badOpt.ok).toBe(false)
    expect(host.getValue<string>('theme')).toBe('mint')
    expect(badOpt.error?.kind).toBe('invalid-value')
  })

  test('localStorage の破損値・型不一致・範囲外値・書き込み例外を Content 停止なしに検証・通知する', () => {
    const store = installMockStorage()
    const issues: EditorIssue[] = []
    const ns = 'test.ns'

    // 1) 型違い (string) と範囲外数値 (999) と不正 JSON を事前注入
    store.set(`${ns}:field:bad-type`, JSON.stringify('not-a-number'))
    store.set(`${ns}:field:out-of-range`, JSON.stringify({ $creo: 1, v: 999 }))
    store.set(`${ns}:field:malformed`, '{broken-json')

    const host = createEditorHost({
      localStorageNamespace: ns,
      onIssue: (i) => issues.push(i),
    })

    host.register([
      makeField({
        id: 'bad-type',
        initial: 40,
        persistence: 'localStorage',
        constraints: { min: 0, max: 100 },
      }),
      makeField({
        id: 'out-of-range',
        initial: 40,
        persistence: 'localStorage',
        constraints: { min: 0, max: 100 },
      }),
      makeField({
        id: 'malformed',
        initial: 40,
        persistence: 'localStorage',
      }),
    ])

    expect(host.getValue<number>('bad-type')).toBe(40)
    expect(host.getValue<number>('out-of-range')).toBe(100)
    expect(host.getValue<number>('malformed')).toBe(40)
    expect(issues.map((i) => `${i.fieldId}:${i.kind}`)).toEqual([
      'bad-type:restore-failed',
      'out-of-range:clamped-value',
      'malformed:restore-failed',
    ])

    // 2) QuotaExceededError で storage 書き込みが失敗してもメモリ値は更新され persisted: false + issue で観測可能
    installMockStorage({ throwOnSet: true })
    const writeRes = host.setValue('out-of-range', 55)
    expect(writeRes.ok).toBe(true)
    expect(writeRes.persisted).toBe(false)
    expect(host.getValue<number>('out-of-range')).toBe(55)
    expect(host.lastIssue()?.kind).toBe('persist-failed')

    // 3) localStorageTarget も型不一致の保存値を拒否して initial にフォールバックする
    const s2 = installMockStorage()
    s2.set(`${ns}:target:zoom`, JSON.stringify('wrong-type'))
    const targetIssues: EditorIssue[] = []
    const lsTarget = localStorageTarget('zoom', 1.0, {
      namespace: ns,
      onIssue: (i) => targetIssues.push(i),
    })
    expect(lsTarget.get()).toBe(1.0)
    expect(targetIssues[0]?.kind).toBe('restore-failed')
  })

  test('Target.set が例外を throw したとき嘘の mirror 更新をせず元の値を保ち target-write-failed を報告する', () => {
    const issues: EditorIssue[] = []
    const host = createEditorHost({ onIssue: (i) => issues.push(i) })

    let backing = 30
    let failWrites = false
    const flakyTarget: Target<number> = {
      id: 'flaky.param',
      initial: 30,
      get: () => backing,
      set: (v) => {
        if (failWrites) throw new Error('Read-only hardware lock')
        backing = v
      },
    }

    let bound!: ReturnType<typeof bind<number>>
    const dispose = createRoot((d) => {
      bound = bind({
        host,
        target: flakyTarget,
        control: number({ min: 0, max: 100 }),
        placement: { label: 'Flaky', semantic: 'tool' },
      })
      return d
    })

    expect(bound()).toBe(30)
    failWrites = true

    const res = host.setValue('flaky.param', 75)
    flush()
    expect(res.ok).toBe(false)
    expect(res.applied).toBe(false)
    expect(res.error?.kind).toBe('target-write-failed')
    // 嘘の 75 にならず、backing / binder() / host.getValue() すべて 30 のまま一致
    expect(backing).toBe(30)
    expect(bound()).toBe(30)
    expect(host.getValue<number>('flaky.param')).toBe(30)
    expect(issues[issues.length - 1]?.kind).toBe('target-write-failed')

    dispose()
  })
})
