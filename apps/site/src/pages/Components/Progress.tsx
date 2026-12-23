import {
  bind,
  boolean,
  number,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'bar 高さ scale (4 / 6 / 10 px 等)',
  },
  {
    attr: 'data-variant',
    values: 'success / warning / error / (default brand)',
    def: 'default',
    meaning: 'fill の色 hint、 semantic 系で完了/警告/失敗 表現',
  },
  {
    attr: 'data-indeterminate',
    values: '"true"',
    def: '—',
    meaning: '進捗未知 (loading)、 fill が animated stripe で循環',
  },
  {
    attr: 'role / aria-valuenow / aria-valuemin / aria-valuemax',
    values: 'WAI-ARIA progressbar',
    def: '—',
    meaning: 'a11y 必須、 screen reader が現値を読む (例: 60%)',
  },
] as const

const TOKENS = [
  { slot: 'track bg', token: 'color.surface.bg-subtle' },
  { slot: 'fill (default)', token: 'color.brand.primary' },
  { slot: 'fill (semantic)', token: 'color.semantic.{success/warning/error}' },
  { slot: 'height (s/m/l)', token: '4 / 6 / 10 px' },
  { slot: 'border-radius', token: 'radius.full (pill)' },
  { slot: 'transition', token: 'motion.duration.normal' },
  { slot: 'spinner color', token: 'color.brand.primary (current variant)' },
] as const

const CODE = `<!-- Determinate (60%) -->
<div class="creo-progress"
     role="progressbar"
     aria-valuenow="60"
     aria-valuemin="0"
     aria-valuemax="100">
  <div class="creo-progress-fill" style="width: 60%"></div>
</div>

<!-- Indeterminate -->
<div class="creo-progress" data-indeterminate="true"
     role="progressbar" aria-label="Loading">
  <div class="creo-progress-fill"></div>
</div>

<!-- Inline spinner -->
<span class="creo-spinner" role="progressbar" aria-label="Loading"></span>

<!-- Semantic variant + size -->
<div class="creo-progress" data-variant="success" data-size="l"
     role="progressbar" aria-valuenow="100" aria-valuemin="0" aria-valuemax="100">
  <div class="creo-progress-fill" style="width: 100%"></div>
</div>`

type ProgressVariant = 'default' | 'success' | 'warning' | 'error'
type ProgressSize = 's' | 'm' | 'l'

export default function Progress() {
  return (
    <ComponentDoc
      title="Progress"
      lead={
        <>
          作業の進捗を visual 表示する indicator です。determinate (% 既知 — bar fill) と
          indeterminate (進捗未知 — animated stripe / spinner) の 2 mode があります。WAI-ARIA{' '}
          <code>progressbar</code> role + <code>aria-valuenow</code>/<code>aria-valuemin</code>/
          <code>aria-valuemax</code> で screen reader に対応します。spinner は inline 用 small size
          です。
        </>
      }
      playgroundHint="playground progress の variant / size / value (slider) / indeterminate を即時編集できます。"
      preview={
        <>
          <ProgressLivePreview />
          <div class="docs-preview-row-label">Determinate (sizes)</div>
          <div
            class="creo-progress"
            data-size="s"
            role="progressbar"
            aria-valuenow={30}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '30%' }} />
          </div>
          <div
            class="creo-progress"
            role="progressbar"
            aria-valuenow={60}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '60%' }} />
          </div>
          <div
            class="creo-progress"
            data-size="l"
            role="progressbar"
            aria-valuenow={85}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '85%' }} />
          </div>

          <div class="docs-preview-row-label">Variants (semantic)</div>
          <div
            class="creo-progress"
            data-variant="success"
            role="progressbar"
            aria-valuenow={100}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '100%' }} />
          </div>
          <div
            class="creo-progress"
            data-variant="warning"
            role="progressbar"
            aria-valuenow={70}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '70%' }} />
          </div>
          <div
            class="creo-progress"
            data-variant="error"
            role="progressbar"
            aria-valuenow={40}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div class="creo-progress-fill" style={{ width: '40%' }} />
          </div>

          <div class="docs-preview-row-label">Indeterminate (loading)</div>
          <div
            class="creo-progress"
            data-indeterminate="true"
            role="progressbar"
            aria-label="Loading"
          >
            <div class="creo-progress-fill" />
          </div>

          <PreviewGroup label="Spinner (inline)">
            <span class="creo-spinner" role="progressbar" aria-label="Loading" />
            <span>Loading…</span>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          <code>role="progressbar"</code> は必須で、determinate なら <code>aria-valuenow</code> /{' '}
          <code>aria-valuemin</code> / <code>aria-valuemax</code> を指定します。
        </>,
        <>
          indeterminate なら <code>aria-label</code> で task を説明します (例:{' '}
          <code>aria-label="Loading file"</code>)。
        </>,
        <>
          <code>prefers-reduced-motion: reduce</code> で indeterminate animation を停止します。
        </>,
        '長期 task (5 秒+) には cancel ボタンを併設します (user agency 確保)。',
        'spinner は inline で text と並べ、単独で flow を blocking しないようにします。',
      ]}
      code={CODE}
    />
  )
}

function ProgressLivePreview() {
  const [variant, setVariant] = createSignal<ProgressVariant>('default')
  const [size, setSize] = createSignal<ProgressSize>('m')
  const [value, setValue] = createSignal(60)
  const [indeterminate, setIndeterminate] = createSignal(false)

  const binders = [
    bind({
      target: signalTarget('progress.variant', variant, (v) => setVariant(v as ProgressVariant)),
      control: select(['default', 'success', 'warning', 'error'] as const),
      placement: { semantic: 'tool', group: 'progress', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('progress.size', size, (v) => setSize(v as ProgressSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'progress', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('progress.value', value, setValue),
      control: number({ variant: 'slider' }),
      placement: { semantic: 'tool', group: 'progress', label: 'Value (%)', order: 3 },
    }),
    bind({
      target: signalTarget('progress.indeterminate', indeterminate, setIndeterminate),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'progress', label: 'Indeterminate', order: 4 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'progress-live-preview' })

  return (
    <EditorPlayground>
      <div
        ref={selectable}
        class="creo-progress"
        data-variant={variant() === 'default' ? undefined : variant()}
        data-size={size() === 'm' ? undefined : size()}
        data-indeterminate={indeterminate() ? 'true' : undefined}
        role="progressbar"
        aria-label={indeterminate() ? 'Loading' : `${value()}%`}
        aria-valuenow={indeterminate() ? undefined : value()}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        <div
          class="creo-progress-fill"
          style={indeterminate() ? undefined : { width: `${value()}%` }}
        />
      </div>
    </EditorPlayground>
  )
}
