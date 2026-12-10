import { CUButton } from '@chronista-club/creo-ui/controls'
import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'
import { A } from '../../ui/RouterLink'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'primary / secondary / outline / ghost / danger',
    def: 'primary',
    meaning: '視覚的強度 (danger = destructive action)',
  },
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: '5 tier convention 中央の m が標準',
  },
  {
    attr: 'disabled',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 pointer-events: none + opacity',
  },
  {
    attr: 'aria-pressed',
    values: '"true" / "false"',
    def: '—',
    meaning: 'toggle button 用、 active state 視覚化',
  },
] as const

const TOKENS = [
  { slot: 'background (primary)', token: '--fill-brand (chroma boost 導出)' },
  { slot: 'background (secondary)', token: '--surface-veil-2 の tonal fill (border 無し)' },
  { slot: 'background (outline)', token: 'transparent + color.surface.border (fill 無し)' },
  { slot: 'background (ghost)', token: 'transparent + hover --surface-veil-1' },
  { slot: 'label color', token: 'color.text.primary (primary/danger 上は --on-fill-* 自動選択)' },
  { slot: 'font-size', token: 'typography.size.{s/m/l}' },
  { slot: 'padding', token: 'spacing.{xs/s/m} × spacing.{s/m/l}' },
  { slot: 'gap (icon + label)', token: 'layout.gap.tight' },
  { slot: 'border-radius', token: 'radius.full (pill — 両サイド半円)' },
  { slot: 'min-height', token: 'layout.target.tap (m/l) / focus (s)' },
] as const

const SOLID_CODE = `import { CUButton } from '@chronista-club/creo-ui/controls'

// variant を signal で切替 → 即座に追従 (再描画で固まらない)
const [primary, setPrimary] = createSignal(true)
<CUButton
  variant={primary() ? 'primary' : 'ghost'}
  onClick={() => setPrimary((v) => !v)}
>
  Toggle variant
</CUButton>

// toggle (aria-pressed) / loading (spinner + disabled + aria-busy)
<CUButton variant="ghost" pressed={on()} onClick={toggle}>★</CUButton>
<CUButton variant="primary" loading={saving()}>Save</CUButton>

// link button: href = 素の <a> / as={A} = solid-router で client-side routing
<CUButton href="/docs" variant="secondary">Docs</CUButton>
<CUButton as={A} href="/sessions" variant="ghost">Sessions</CUButton>`

const CODE = `<!-- Primary -->
<button type="button" class="creo-btn" data-variant="primary">保存</button>

<!-- Secondary, small -->
<button type="button" class="creo-btn" data-variant="secondary" data-size="s">キャンセル</button>

<!-- Ghost, large, toggle -->
<button type="button" class="creo-btn" data-variant="ghost" data-size="l" aria-pressed="true">
  Editor Mode ON
</button>

<!-- Disabled -->
<button type="button" class="creo-btn" data-variant="primary" disabled>Saving…</button>`

type ButtonVariant = 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger'
type ButtonSize = 's' | 'm' | 'l'

export default function Button() {
  return (
    <ComponentDoc
      title="Button"
      lead={
        <>
          User intent を起動する atomic action trigger。 typography と color token
          が最も目立つ形で出る "digital handshake" 的 element。 native <code>&lt;button&gt;</code>{' '}
          を CSS class で装飾、 pointer / keyboard / a11y は browser に任せる。
        </>
      }
      previewHelper={
        <>
          <kbd>Ctrl+Shift+E</kbd> (or <kbd>⌘+Shift+E</kbd>) か下の toggle で Editor Mode ON →
          floating inspector panel から playground button の variant / size / label / state
          を即時編集できる。 「画面から選ぶ」を押してから playground button を click するとその
          instance に field が絞られる (selection)。{' '}
          <A href="/concepts/editor-mode">Editor Mode protocol</A> も参照。 <br />
          padding / corner radius は編集対象にしていない。 button.css は上書き用の tweak var (
          <code>--_btn-pad-x</code> / <code>--_btn-pad-y</code> / <code>--_btn-radius</code>) を
          持っていて、 利用する app 側ではそれを使って自分の文脈に寄せられる。 ただしこの site が
          見せるのは <strong>素の creo-ui = standard の姿</strong> なので、 showcase 側からは
          触らない。 radius は常に pill (<code>radius.full</code>) — これは寸法ではなく
          「高さの半分にせよ」という指示で、 size / density / text 量が変わっても CSS が自動で
          半円を保つ。
        </>
      }
      preview={
        <>
          <ButtonLivePreview />
          <PreviewGroup label="Variants × Sizes">
            <button type="button" class="creo-btn" data-variant="primary" data-size="s">
              Primary s
            </button>
            <button type="button" class="creo-btn" data-variant="primary" data-size="m">
              Primary m
            </button>
            <button type="button" class="creo-btn" data-variant="primary" data-size="l">
              Primary l
            </button>
            <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
              Secondary s
            </button>
            <button type="button" class="creo-btn" data-variant="secondary" data-size="m">
              Secondary m
            </button>
            <button type="button" class="creo-btn" data-variant="secondary" data-size="l">
              Secondary l
            </button>
            <button type="button" class="creo-btn" data-variant="ghost" data-size="s">
              Ghost s
            </button>
            <button type="button" class="creo-btn" data-variant="ghost" data-size="m">
              Ghost m
            </button>
            <button type="button" class="creo-btn" data-variant="ghost" data-size="l">
              Ghost l
            </button>
            <button type="button" class="creo-btn" data-variant="outline" data-size="s">
              Outline s
            </button>
            <button type="button" class="creo-btn" data-variant="outline" data-size="m">
              Outline m
            </button>
            <button type="button" class="creo-btn" data-variant="outline" data-size="l">
              Outline l
            </button>
            <button type="button" class="creo-btn" data-variant="danger" data-size="s">
              Danger s
            </button>
            <button type="button" class="creo-btn" data-variant="danger" data-size="m">
              Danger m
            </button>
            <button type="button" class="creo-btn" data-variant="danger" data-size="l">
              Danger l
            </button>
          </PreviewGroup>
          <PreviewGroup label="States">
            <button type="button" class="creo-btn" data-variant="primary" disabled>
              Disabled
            </button>
            <button type="button" class="creo-btn" data-variant="ghost" aria-pressed="true">
              Toggle ON
            </button>
            <button type="button" class="creo-btn" data-variant="ghost" aria-pressed="false">
              Toggle OFF
            </button>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <section>
          <h2 class="docs-section-title">
            SolidJS API — <code>@chronista-club/creo-ui/controls</code>
          </h2>
          <p class="docs-page-lead">
            素の <code>&lt;button class="creo-btn"&gt;</code> を type-safe に wrap した{' '}
            <code>&lt;CUButton&gt;</code> primitive。 <code>variant</code> / <code>size</code> /{' '}
            <code>pressed</code> / <code>loading</code> を <strong>signal で動的に</strong>変えても
            class / data 属性が追従する (eager な class 計算を持たず、 描画毎に props から導出)。{' '}
            描画先は <code>as</code> &gt; <code>href</code> &gt; <code>&lt;button&gt;</code>{' '}
            の優先で解決 (<code>as={'{A}'}</code> で solid-router の client-side routing link button
            に)。
          </p>
          <div class="docs-component-preview">
            <div class="docs-preview-row-label">Reactive variant (signal 追従の実証)</div>
            <CUButtonReactiveDemo />
          </div>
          <pre class="docs-code">
            <code>{SOLID_CODE}</code>
          </pre>
        </section>
      }
      accessibility={[
        <>
          semantic: <code>&lt;button&gt;</code> element を使う (<code>&lt;a&gt;</code>{' '}
          で見た目だけ真似しない)
        </>,
        'keyboard: Tab でフォーカス、 Enter / Space で activate (native 挙動)',
        <>
          <code>:focus-visible</code> で focus ring を出す (pointer click では出さない)
        </>,
        <>
          disabled: <code>disabled</code> 属性 (aria-disabled より真の disabled を優先)
        </>,
        <>
          toggle: <code>aria-pressed="true" | "false"</code> を付与
        </>,
        'min tap size: md / lg は自動的に 44pt 以上 (Apple HIG)',
      ]}
      doList={[
        <>
          primary は page 内で <strong>最大 1 つ</strong> (明確な次アクション)
        </>,
        'secondary は代替アクション (キャンセル、 戻る)',
        'ghost は密度の高い UI (toolbar、 inline action)',
        '44pt tap target を守る',
      ]}
      dontList={[
        'primary を乱発しない (視覚的 hierarchy が崩れる)',
        'ghost を primary 的に使わない (起動の強度が弱い)',
        <>
          button を link 代わりに使わない (別 resource へなら <code>&lt;a&gt;</code>)
        </>,
        'hardcode の px / 色を書かない',
      ]}
    >
      <DocSection title="Code">
        <pre class="docs-code">
          <code>{CODE}</code>
        </pre>
        <p class="docs-page-helper">
          詳細 spec:{' '}
          <a
            href="https://github.com/chronista-club/creo-ui/blob/main/docs/components/button.md"
            target="_blank"
            rel="noopener noreferrer"
          >
            docs/components/button.md ↗
          </a>
        </p>
      </DocSection>
    </ComponentDoc>
  )
}

function CUButtonReactiveDemo() {
  const [primary, setPrimary] = createSignal(true)
  const [pressed, setPressed] = createSignal(false)
  const [loading, setLoading] = createSignal(false)

  const runLoading = () => {
    setLoading(true)
    setTimeout(() => setLoading(false), 1500)
  }

  return (
    <div class="cu-row cu-gap-s cu-center docs-preview-grid">
      <CUButton variant={primary() ? 'primary' : 'ghost'} onClick={() => setPrimary((v) => !v)}>
        variant: {primary() ? 'primary' : 'ghost'} (click)
      </CUButton>
      <CUButton variant="ghost" pressed={pressed()} onClick={() => setPressed((v) => !v)}>
        toggle: {pressed() ? 'ON' : 'OFF'}
      </CUButton>
      <CUButton variant="primary" loading={loading()} onClick={runLoading}>
        {loading() ? 'Generating…' : 'loading (click)'}
      </CUButton>
      <CUButton as={A} href="/concepts/editor-mode" variant="secondary">
        router link (as={'{A}'})
      </CUButton>
    </div>
  )
}

function ButtonLivePreview() {
  const [variant, setVariant] = createSignal<ButtonVariant>('primary')
  const [size, setSize] = createSignal<ButtonSize>('m')
  const [disabled, setDisabled] = createSignal(false)
  const [loading, setLoading] = createSignal(false)
  const [label, setLabel] = createSignal('Click me')

  // --_btn-pad-* / --_btn-radius は bind 時 documentRoot に初期値が書かれ size 別 default を潰すため showcase では触らない
  const binders = [
    bind({
      target: signalTarget('btn.variant', variant, (v) => setVariant(v as ButtonVariant)),
      control: select(['primary', 'secondary', 'outline', 'ghost', 'danger'] as const),
      placement: { semantic: 'tool', group: 'button', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('btn.size', size, (v) => setSize(v as ButtonSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'button', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('btn.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'button', label: 'Disabled', order: 3 },
    }),
    bind({
      target: signalTarget('btn.loading', loading, setLoading),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'button', label: 'Loading', order: 4 },
    }),
    bind({
      target: signalTarget('btn.label', label, setLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Button label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'button-live-preview' })

  return (
    <EditorPlayground>
      <CUButton
        ref={selectable}
        variant={variant()}
        size={size()}
        disabled={disabled()}
        loading={loading()}
      >
        {label()}
      </CUButton>
    </EditorPlayground>
  )
}
