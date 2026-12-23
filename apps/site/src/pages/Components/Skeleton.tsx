import {
  bind,
  number,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-shape',
    values: 'text / circle / rect',
    def: 'rect',
    meaning: 'placeholder の形 — text (1 行)、 circle (avatar / icon)、 rect (image / card)',
  },
  {
    attr: 'data-size (with text shape)',
    values: 's / l',
    def: 'm',
    meaning: 'text の高さ scale (s = 12px、 m = 16px、 l = 20px 等)',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.bg-subtle' },
  { slot: 'shimmer gradient', token: 'linear-gradient with color.surface.bg-subtle stops' },
  { slot: 'animation', token: 'shimmer 1.4s ease-in-out infinite' },
  { slot: 'border-radius (text/rect)', token: 'radius.xs' },
  { slot: 'border-radius (circle)', token: 'radius.full' },
  { slot: 'reduced-motion', token: 'animation: none (a11y 配慮)' },
] as const

const CODE = `<!-- Text lines -->
<span class="creo-skeleton" data-shape="text"></span>
<span class="creo-skeleton" data-shape="text" data-size="s"></span>

<!-- Circle (avatar) -->
<span class="creo-skeleton" data-shape="circle" style="width: 44px; height: 44px"></span>

<!-- Rect (image) -->
<span class="creo-skeleton" data-shape="rect" style="width: 100%; height: 160px"></span>

<!-- Card placeholder (composite) -->
<article class="creo-card" aria-busy="true">
  <span class="creo-skeleton" data-shape="rect" style="height: 160px"></span>
  <span class="creo-skeleton" data-shape="text" data-size="l"></span>
  <span class="creo-skeleton" data-shape="text"></span>
  <span class="creo-skeleton" data-shape="text" style="width: 40%"></span>
</article>`

type SkeletonShape = 'text' | 'circle' | 'rect'

export default function Skeleton() {
  return (
    <ComponentDoc
      title="Skeleton"
      lead={
        <>
          loading 中の content shape placeholder です。spinner と異なり{' '}
          <strong>最終 layout の形を hint</strong> することで perceived performance が向上します
          (user は "何が来るか" を視覚的に予測できます)。3 shape (text / circle / rect)
          を組み合わせて article preview / avatar list / image card 等を作ります。
          <code>prefers-reduced-motion: reduce</code> で shimmer を停止します。
        </>
      }
      playgroundHint="playground skeleton の shape / width / height を即時編集できます。"
      preview={
        <>
          <SkeletonLivePreview />
          <div class="docs-preview-row-label">Shapes</div>
          <div
            class="cu-col cu-gap-s docs-preview-stack"
            style={{ width: '320px', gap: 'var(--spacing-s)' }}
          >
            <span class="creo-skeleton" data-shape="text" data-size="l" />
            <span class="creo-skeleton" data-shape="text" />
            <span class="creo-skeleton" data-shape="text" data-size="s" />
            <div style={{ display: 'flex', gap: 'var(--spacing-s)', 'align-items': 'center' }}>
              <span
                class="creo-skeleton"
                data-shape="circle"
                style={{ width: '44px', height: '44px' }}
              />
              <div style={{ flex: 1 }}>
                <span class="creo-skeleton" data-shape="text" />
                <span class="creo-skeleton" data-shape="text" data-size="s" />
              </div>
            </div>
            <span
              class="creo-skeleton"
              data-shape="rect"
              style={{ width: '100%', height: '120px' }}
            />
          </div>

          <div class="docs-preview-row-label">Card placeholder (composite example)</div>
          <article
            class="creo-card"
            style={{
              width: '320px',
              display: 'flex',
              'flex-direction': 'column',
              gap: 'var(--spacing-s)',
            }}
          >
            <span
              class="creo-skeleton"
              data-shape="rect"
              style={{ width: '100%', height: '160px' }}
            />
            <span class="creo-skeleton" data-shape="text" data-size="l" />
            <span class="creo-skeleton" data-shape="text" />
            <span class="creo-skeleton" data-shape="text" />
            <span class="creo-skeleton" data-shape="text" data-size="s" style={{ width: '40%' }} />
          </article>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Skeleton vs Spinner">
          <ul class="docs-bullet-list">
            <li>
              <strong>Skeleton</strong> — content shape を hint するため perceived performance
              が高く、数百 ms 以上の load (block render 系) に向いています。
            </li>
            <li>
              <strong>Spinner</strong> — content の形が予測できない場合や、短い load (button click
              feedback 等) に向いています。
            </li>
            <li>
              "何が来るか分かっている" なら skeleton、"とりあえず処理中" なら spinner を使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          container に <code>aria-busy="true"</code> を付与し、完了したら削除します (screen reader
          が "loading" を読み上げます)。
        </>,
        <>
          skeleton 自体は装飾のため、<code>aria-hidden="true"</code> でも構いません (text 内容が 0
          のため)。
        </>,
        <>
          <code>prefers-reduced-motion: reduce</code> で shimmer animation を停止します (CSS で自動
          fallback します)。
        </>,
        'load 完了で skeleton を real content に置換します。layout shift を防ぐため形を一致させます。',
        '長期 load (5 秒+) では skeleton + cancel button + retry などの progressive UI を検討してください。',
      ]}
      code={CODE}
    />
  )
}

function SkeletonLivePreview() {
  const [shape, setShape] = createSignal<SkeletonShape>('rect')
  const [width, setWidth] = createSignal(280)
  const [height, setHeight] = createSignal(80)

  const binders = [
    bind({
      target: signalTarget('skeleton.shape', shape, (v) => setShape(v as SkeletonShape)),
      control: select(['text', 'circle', 'rect'] as const),
      placement: { semantic: 'tool', group: 'skeleton', label: 'Shape', order: 1 },
    }),
    bind({
      target: signalTarget('skeleton.width', width, setWidth),
      control: number({ variant: 'slider' }),
      placement: { semantic: 'tool', group: 'skeleton', label: 'Width (px)', order: 2 },
    }),
    bind({
      target: signalTarget('skeleton.height', height, setHeight),
      control: number({ variant: 'slider' }),
      placement: { semantic: 'tool', group: 'skeleton', label: 'Height (px)', order: 3 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'skeleton-live-preview' })

  return (
    <EditorPlayground>
      <span
        ref={selectable}
        class="creo-skeleton"
        data-shape={shape() === 'rect' ? undefined : shape()}
        style={{ width: `${width()}px`, height: `${height()}px` }}
        aria-hidden="true"
      />
    </EditorPlayground>
  )
}
