import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-cols',
    values: '1 / 2 / 3 / 4 / 6 / 12 / auto-xs / auto-s / auto-m / auto-l / auto-xl',
    def: '12',
    meaning:
      'column 数。auto-* は responsive（min-column-width 基準で auto-fit、5 tier xs/s/m/l/xl）です。',
  },
  {
    attr: 'data-gap',
    values: 'xs / s / m / l / xl',
    def: 'm',
    meaning: '5 tier convention、 cell 間 gap (spacing token と同 tier)',
  },
] as const

const TOKENS = [
  { slot: 'gap (xs/s/m/l/xl)', token: 'spacing.{xs/s/m/l/xl}' },
  { slot: 'display', token: 'grid' },
  { slot: 'auto-xs/s/m/l/xl minmax', token: '120 / 160 / 220 / 280 / 320 px' },
] as const

const CODE = `<!-- 3 column -->
<div class="creo-grid" data-cols="3">
  <div>1</div><div>2</div><div>3</div>
  <div>4</div><div>5</div><div>6</div>
</div>

<!-- Auto-fit (responsive) -->
<div class="creo-grid" data-cols="auto-m">
  <article class="creo-card">a</article>
  <article class="creo-card">b</article>
  <article class="creo-card">c</article>
</div>

<!-- 12 column with span (CSS Grid 標準) -->
<div class="creo-grid">
  <div style="grid-column: span 4">sidebar</div>
  <div style="grid-column: span 8">main</div>
</div>

<!-- Tight gap -->
<div class="creo-grid" data-cols="6" data-gap="xs">
  ...
</div>`

const GRID_COLS = [
  '1',
  '2',
  '3',
  '4',
  '6',
  '12',
  'auto-xs',
  'auto-s',
  'auto-m',
  'auto-l',
  'auto-xl',
] as const
const GRID_GAPS = ['xs', 's', 'm', 'l', 'xl'] as const
const GRID_COUNTS = ['3', '4', '6', '8', '12'] as const

type GridCols = (typeof GRID_COLS)[number]
type GridGap = (typeof GRID_GAPS)[number]
type GridCount = (typeof GRID_COUNTS)[number]

export default function Grid() {
  const Cell = (text: string) => (
    <div
      class="creo-card"
      data-padding="s"
      style={{ 'text-align': 'center', 'font-family': 'var(--typography-family-sans)' }}
    >
      {text}
    </div>
  )

  return (
    <ComponentDoc
      title="Grid"
      lead={
        <>
          CSS Grid による 2D layout primitive です。column 数は <code>data-cols</code>{' '}
          で指定（1/2/3/4/6/12）できるほか、<code>auto-xs/s/m/l/xl</code> による responsive
          auto-fit（spacing convention と整合した 5 tier）にも対応しています。gap は 5 段階の token
          で制御でき、dashboard / image gallery / card list などに適しています。
        </>
      }
      playgroundHint="playground grid の columns / gap / cell 数 / cell text を即時編集できます。"
      preview={
        <>
          <GridLivePreview />
          <div class="docs-preview-row-label">3 columns</div>
          <div class="creo-grid" data-cols="3">
            {Cell('1')}
            {Cell('2')}
            {Cell('3')}
            {Cell('4')}
            {Cell('5')}
            {Cell('6')}
          </div>

          <div class="docs-preview-row-label">4 columns + gap "l"</div>
          <div class="creo-grid" data-cols="4" data-gap="l">
            {Cell('a')}
            {Cell('b')}
            {Cell('c')}
            {Cell('d')}
          </div>

          <div class="docs-preview-row-label">Auto-fit (min 220px、 responsive)</div>
          <div class="creo-grid" data-cols="auto-m">
            {Cell('auto 1')}
            {Cell('auto 2')}
            {Cell('auto 3')}
            {Cell('auto 4')}
            {Cell('auto 5')}
          </div>

          <div class="docs-preview-row-label">12 column (default、 reading 例)</div>
          <div class="creo-grid">
            <div class="creo-card" data-padding="s" style={{ 'grid-column': 'span 4' }}>
              span 4
            </div>
            <div class="creo-card" data-padding="s" style={{ 'grid-column': 'span 8' }}>
              span 8
            </div>
            <div class="creo-card" data-padding="s" style={{ 'grid-column': 'span 6' }}>
              span 6
            </div>
            <div class="creo-card" data-padding="s" style={{ 'grid-column': 'span 6' }}>
              span 6
            </div>
            <div class="creo-card" data-padding="s" style={{ 'grid-column': 'span 12' }}>
              span 12 (full)
            </div>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Grid vs Stack">
          <ul class="docs-bullet-list">
            <li>
              <strong>Grid</strong> — 2D（行 × 列）で column 数を制御し、cell に span
              を持たせることもできます。
            </li>
            <li>
              <strong>Stack</strong> — 1D（縦または横）の flex ベースで、list や toolbar
              に使います。
            </li>
            <li>
              <code>data-cols="auto-*"</code> は responsive 動作になり、container 幅に応じて column
              数が自動で決まります（5 tier）。
            </li>
          </ul>
        </DocSection>
      }
      code={CODE}
    />
  )
}

function GridLivePreview() {
  const [cols, setCols] = createSignal<GridCols>('3')
  const [gap, setGap] = createSignal<GridGap>('m')
  const [count, setCount] = createSignal<GridCount>('6')
  const [cellText, setCellText] = createSignal('Cell')

  const binders = [
    bind({
      target: signalTarget('grid.cols', cols, (v) => setCols(v as GridCols)),
      control: select(GRID_COLS),
      placement: { semantic: 'tool', group: 'grid', label: 'Columns', order: 1 },
    }),
    bind({
      target: signalTarget('grid.gap', gap, (v) => setGap(v as GridGap)),
      control: select(GRID_GAPS),
      placement: { semantic: 'tool', group: 'grid', label: 'Gap', order: 2 },
    }),
    bind({
      target: signalTarget('grid.count', count, (v) => setCount(v as GridCount)),
      control: select(GRID_COUNTS),
      placement: { semantic: 'tool', group: 'grid', label: 'Cells', order: 3 },
    }),
    bind({
      target: signalTarget('grid.cellText', cellText, setCellText),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Cell text', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'grid-live-preview' })

  return (
    <EditorPlayground>
      <div
        ref={selectable}
        class="creo-grid"
        data-cols={cols()}
        data-gap={gap()}
        style={{ width: '100%' }}
      >
        {Array.from({ length: Number(count()) }, (_, i) => (
          <div
            class="creo-card"
            data-padding="s"
            style={{ 'text-align': 'center', 'font-family': 'var(--typography-family-sans)' }}
          >
            {cellText()} {i + 1}
          </div>
        ))}
      </div>
    </EditorPlayground>
  )
}
