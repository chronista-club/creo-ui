import {
  bind,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: '5 tier convention、 dense header なら s、 hero page なら l',
  },
  {
    attr: 'data-separator',
    values: 'default (chevron) / slash / dot',
    def: 'default',
    meaning: 'item 間の分隔記号 — chevron "›" / slash "/" / dot "·"',
  },
  {
    attr: 'aria-label="breadcrumb"',
    values: '(string)',
    def: '—',
    meaning: 'nav 要素に必須、 screen reader 認識用',
  },
  {
    attr: 'aria-current="page"',
    values: '"page"',
    def: '—',
    meaning: '現在 page 項目に必須、 link でなく text として render',
  },
] as const

const TOKENS = [
  { slot: 'text (link)', token: 'color.text.secondary' },
  { slot: 'text (current page)', token: 'color.text.primary' },
  { slot: 'separator color', token: 'color.text.tertiary' },
  { slot: 'gap (item + separator)', token: 'layout.gap.tight' },
  { slot: 'font-size', token: 'typography.size.{s/m/l}' },
] as const

const CODE = `<nav class="creo-breadcrumbs" aria-label="breadcrumb">
  <ol class="creo-breadcrumbs-list">
    <li class="creo-breadcrumbs-item">
      <a class="creo-breadcrumbs-link" href="/">Home</a>
    </li>
    <li class="creo-breadcrumbs-item">
      <a class="creo-breadcrumbs-link" href="/foundations">Foundations</a>
    </li>
    <li class="creo-breadcrumbs-item" aria-current="page">Color</li>
  </ol>
</nav>

<!-- Slash separator -->
<nav class="creo-breadcrumbs" data-separator="slash" aria-label="breadcrumb">
  ...
</nav>`

type BreadcrumbsSize = 's' | 'm' | 'l'
type BreadcrumbsSeparator = 'default' | 'slash' | 'dot'

export default function Breadcrumbs() {
  return (
    <ComponentDoc
      title="Breadcrumbs"
      lead={
        <>
          階層 navigation のパンくずリストです。user の現在位置を context として示し、上位 page
          への即時ジャンプを提供します。native HTML の <code>&lt;nav&gt;</code> +{' '}
          <code>&lt;ol&gt;</code> による順序付きリストで a11y を自動的に確保し、separator は{' '}
          <code>::after</code> pseudo 要素で挿入するため余分な markup は不要です。
        </>
      }
      playgroundHint="playground breadcrumbs の size / separator を即時編集できます。"
      preview={
        <>
          <BreadcrumbsLivePreview />
          <div class="docs-preview-row-label">Default (chevron separator)</div>
          <nav class="creo-breadcrumbs" aria-label="breadcrumb">
            <ol class="creo-breadcrumbs-list">
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#home">
                  Home
                </a>
              </li>
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#foundations">
                  Foundations
                </a>
              </li>
              <li class="creo-breadcrumbs-item" aria-current="page">
                Color
              </li>
            </ol>
          </nav>

          <div class="docs-preview-row-label">Slash separator</div>
          <nav class="creo-breadcrumbs" data-separator="slash" aria-label="breadcrumb">
            <ol class="creo-breadcrumbs-list">
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#docs">
                  docs
                </a>
              </li>
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#components">
                  components
                </a>
              </li>
              <li class="creo-breadcrumbs-item" aria-current="page">
                breadcrumbs
              </li>
            </ol>
          </nav>

          <div class="docs-preview-row-label">Dot separator</div>
          <nav class="creo-breadcrumbs" data-separator="dot" aria-label="breadcrumb">
            <ol class="creo-breadcrumbs-list">
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#a">
                  Workspace
                </a>
              </li>
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#b">
                  Project
                </a>
              </li>
              <li class="creo-breadcrumbs-item" aria-current="page">
                README.md
              </li>
            </ol>
          </nav>

          <div class="docs-preview-row-label">Sizes</div>
          <nav class="creo-breadcrumbs" data-size="s" aria-label="breadcrumb s">
            <ol class="creo-breadcrumbs-list">
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#h">
                  Home
                </a>
              </li>
              <li class="creo-breadcrumbs-item" aria-current="page">
                Page (s)
              </li>
            </ol>
          </nav>
          <nav class="creo-breadcrumbs" data-size="l" aria-label="breadcrumb l">
            <ol class="creo-breadcrumbs-list">
              <li class="creo-breadcrumbs-item">
                <a class="creo-breadcrumbs-link" href="#h">
                  Home
                </a>
              </li>
              <li class="creo-breadcrumbs-item" aria-current="page">
                Page (l)
              </li>
            </ol>
          </nav>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          wrapper には <code>&lt;nav aria-label="breadcrumb"&gt;</code>、list には階層の順序を表す{' '}
          <code>&lt;ol&gt;</code> を使います。
        </>,
        <>
          現在 page には <code>aria-current="page"</code> を付け、link ではなく <code>span</code> や
          text で描画します。
        </>,
        <>
          separator は CSS の <code>::after</code> で描画するため markup 不要で、screen reader
          にも読み飛ばされます。
        </>,
        '長い path は中略できますが、user が現在地を見失わない範囲に留めます。',
        '3〜5 hop が理想です。7 hop 以上ある page は情報設計（IA）を見直すサインになります。',
      ]}
      code={CODE}
    />
  )
}

function BreadcrumbsLivePreview() {
  const [size, setSize] = createSignal<BreadcrumbsSize>('m')
  const [separator, setSeparator] = createSignal<BreadcrumbsSeparator>('default')

  const binders = [
    bind({
      target: signalTarget('breadcrumbs.size', size, (v) => setSize(v as BreadcrumbsSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'breadcrumbs', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('breadcrumbs.separator', separator, (v) =>
        setSeparator(v as BreadcrumbsSeparator),
      ),
      control: select(['default', 'slash', 'dot'] as const),
      placement: { semantic: 'tool', group: 'breadcrumbs', label: 'Separator', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'breadcrumbs-live-preview' })

  return (
    <EditorPlayground>
      <nav
        ref={selectable}
        class="creo-breadcrumbs"
        data-size={size() === 'm' ? undefined : size()}
        data-separator={separator() === 'default' ? undefined : separator()}
        aria-label="breadcrumb editor demo"
      >
        <ol class="creo-breadcrumbs-list">
          <li class="creo-breadcrumbs-item">
            <a class="creo-breadcrumbs-link" href="#home">
              Home
            </a>
          </li>
          <li class="creo-breadcrumbs-item">
            <a class="creo-breadcrumbs-link" href="#components">
              Components
            </a>
          </li>
          <li class="creo-breadcrumbs-item" aria-current="page">
            Breadcrumbs
          </li>
        </ol>
      </nav>
    </EditorPlayground>
  )
}
