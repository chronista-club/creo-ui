import {
  bind,
  number,
  select,
  signalTarget,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, For } from 'solid-js'
import { ComponentDoc, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'default / compact',
    def: 'default',
    meaning: 'compact は ellipsis 圧縮 (5+ pages を "1 … 7 8 9 … 100" 形式)',
  },
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: '5 tier convention、 table footer なら s、 mobile-first なら l (tap target)',
  },
  {
    attr: 'data-action (on .creo-pagination-item)',
    values: 'prev / next',
    def: '—',
    meaning: '矢印 button の意味、 chevron icon を render',
  },
  {
    attr: 'aria-current="page"',
    values: '"page"',
    def: '—',
    meaning: '現在 page item に必須、 visual + a11y で active state',
  },
  {
    attr: 'aria-label (on nav)',
    values: '"pagination"',
    def: '—',
    meaning: 'screen reader 認識用、 nav 要素に必須',
  },
] as const

const TOKENS = [
  { slot: 'item bg (default)', token: 'transparent' },
  { slot: 'item bg (hover)', token: 'color.surface.bg-subtle' },
  { slot: 'item bg (current)', token: 'color.brand.primary-subtle' },
  { slot: 'item color (default)', token: 'color.text.secondary' },
  { slot: 'item color (current)', token: 'color.brand.primary' },
  { slot: 'item size (s/m/l)', token: '32 / 40 / 44 px (l = tap target)' },
  { slot: 'gap', token: 'layout.gap.tight' },
  { slot: 'border-radius', token: 'radius.s' },
] as const

const CODE = `<nav class="creo-pagination" aria-label="pagination">
  <ol class="creo-pagination-list">
    <li>
      <button type="button" class="creo-pagination-item"
              data-action="prev" aria-label="previous">‹</button>
    </li>
    <li><button type="button" class="creo-pagination-item">1</button></li>
    <li><button type="button" class="creo-pagination-item"
                aria-current="page">2</button></li>
    <li><button type="button" class="creo-pagination-item">3</button></li>
    <li>
      <button type="button" class="creo-pagination-item"
              data-action="next" aria-label="next">›</button>
    </li>
  </ol>
</nav>

<!-- Compact with ellipsis -->
<nav class="creo-pagination" data-variant="compact" aria-label="pagination">
  <ol class="creo-pagination-list">
    <li><button class="creo-pagination-item">1</button></li>
    <li><span class="creo-pagination-ellipsis" aria-hidden>…</span></li>
    <li><button class="creo-pagination-item" aria-current="page">8</button></li>
    ...
  </ol>
</nav>`

type PaginationVariant = 'default' | 'compact'
type PaginationSize = 's' | 'm' | 'l'

export default function Pagination() {
  return (
    <ComponentDoc
      title="Pagination"
      lead={
        <>
          page 群を行き来する numbered navigation です。native <code>&lt;nav&gt;</code> +{' '}
          <code>&lt;ol&gt;</code> + 順序付き list で a11y を確保し、<code>aria-current="page"</code>{' '}
          で現在 page を明示します。prev/next の chevron は <code>data-action</code>{' '}
          で示し、ellipsis (<code>…</code>) で長 list を圧縮します。
        </>
      }
      playgroundHint="playground pagination の variant / size / current page を即時編集できます。"
      preview={
        <>
          <PaginationLivePreview />
          <div class="docs-preview-row-label">Default (full pages)</div>
          <nav class="creo-pagination" aria-label="pagination">
            <ol class="creo-pagination-list">
              <li>
                <button
                  type="button"
                  class="creo-pagination-item"
                  data-action="prev"
                  aria-label="previous page"
                >
                  ‹
                </button>
              </li>
              {[1, 2, 3, 4, 5].map((n) => (
                <li>
                  <button
                    type="button"
                    class="creo-pagination-item"
                    aria-current={n === 2 ? 'page' : undefined}
                  >
                    {n}
                  </button>
                </li>
              ))}
              <li>
                <button
                  type="button"
                  class="creo-pagination-item"
                  data-action="next"
                  aria-label="next page"
                >
                  ›
                </button>
              </li>
            </ol>
          </nav>

          <div class="docs-preview-row-label">Compact (with ellipsis)</div>
          <nav class="creo-pagination" data-variant="compact" aria-label="pagination compact">
            <ol class="creo-pagination-list">
              <li>
                <button
                  type="button"
                  class="creo-pagination-item"
                  data-action="prev"
                  aria-label="previous"
                >
                  ‹
                </button>
              </li>
              <li>
                <button type="button" class="creo-pagination-item">
                  1
                </button>
              </li>
              <li>
                <span class="creo-pagination-ellipsis" aria-hidden="true">
                  …
                </span>
              </li>
              {[7, 8, 9].map((n) => (
                <li>
                  <button
                    type="button"
                    class="creo-pagination-item"
                    aria-current={n === 8 ? 'page' : undefined}
                  >
                    {n}
                  </button>
                </li>
              ))}
              <li>
                <span class="creo-pagination-ellipsis" aria-hidden="true">
                  …
                </span>
              </li>
              <li>
                <button type="button" class="creo-pagination-item">
                  100
                </button>
              </li>
              <li>
                <button
                  type="button"
                  class="creo-pagination-item"
                  data-action="next"
                  aria-label="next"
                >
                  ›
                </button>
              </li>
            </ol>
          </nav>

          <div class="docs-preview-row-label">Sizes</div>
          <nav class="creo-pagination" data-size="s" aria-label="pagination s">
            <ol class="creo-pagination-list">
              {[1, 2, 3].map((n) => (
                <li>
                  <button
                    type="button"
                    class="creo-pagination-item"
                    aria-current={n === 1 ? 'page' : undefined}
                  >
                    {n}
                  </button>
                </li>
              ))}
            </ol>
          </nav>
          <nav class="creo-pagination" data-size="l" aria-label="pagination l">
            <ol class="creo-pagination-list">
              {[1, 2, 3].map((n) => (
                <li>
                  <button
                    type="button"
                    class="creo-pagination-item"
                    aria-current={n === 1 ? 'page' : undefined}
                  >
                    {n}
                  </button>
                </li>
              ))}
            </ol>
          </nav>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          wrapper は <code>&lt;nav aria-label="pagination"&gt;</code>、list は順序付き{' '}
          <code>&lt;ol&gt;</code> にします。
        </>,
        <>
          現在 page に <code>aria-current="page"</code> を付与し、visual + screen reader
          の両方に対応します。
        </>,
        <>
          prev / next は icon-only なら <code>aria-label</code> が必須です (例:{' '}
          <code>aria-label="previous page"</code>)。
        </>,
        <>
          ellipsis は装飾のため、<code>aria-hidden="true"</code> で screen reader
          に読み飛ばさせます。
        </>,
        'tap target ≥ 44pt (l variant) を mobile-first で守ります。',
      ]}
      code={CODE}
    />
  )
}

function PaginationLivePreview() {
  const [variant, setVariant] = createSignal<PaginationVariant>('default')
  const [size, setSize] = createSignal<PaginationSize>('m')
  const [current, setCurrent] = createSignal(3)
  const totalPages = 7

  const binders = [
    bind({
      target: signalTarget('pagination.variant', variant, (v) =>
        setVariant(v as PaginationVariant),
      ),
      control: select(['default', 'compact'] as const),
      placement: { semantic: 'tool', group: 'pagination', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('pagination.size', size, (v) => setSize(v as PaginationSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'pagination', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('pagination.current', current, setCurrent),
      control: number({ variant: 'slider' }),
      placement: { semantic: 'tool', group: 'pagination', label: 'Current page', order: 3 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'pagination-live-preview' })

  return (
    <EditorPlayground>
      <nav
        ref={selectable}
        class="creo-pagination"
        data-variant={variant() === 'default' ? undefined : variant()}
        data-size={size() === 'm' ? undefined : size()}
        aria-label="pagination editor demo"
      >
        <ol class="creo-pagination-list">
          <li>
            <button
              type="button"
              class="creo-pagination-item"
              data-action="prev"
              aria-label="previous page"
              disabled={current() <= 1}
              onClick={() => setCurrent(Math.max(1, current() - 1))}
            >
              ‹
            </button>
          </li>
          <For each={Array.from({ length: totalPages }, (_, i) => i + 1)}>
            {(p) => (
              <li>
                <button
                  type="button"
                  class="creo-pagination-item"
                  aria-current={current() === p ? 'page' : undefined}
                  onClick={() => setCurrent(p)}
                >
                  {p}
                </button>
              </li>
            )}
          </For>
          <li>
            <button
              type="button"
              class="creo-pagination-item"
              data-action="next"
              aria-label="next page"
              disabled={current() >= totalPages}
              onClick={() => setCurrent(Math.min(totalPages, current() + 1))}
            >
              ›
            </button>
          </li>
        </ol>
      </nav>
    </EditorPlayground>
  )
}
