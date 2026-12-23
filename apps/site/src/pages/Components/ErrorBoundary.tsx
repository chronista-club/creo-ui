import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, Show } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'
import { A } from '../../ui/RouterLink'

const PROPS = [
  {
    attr: 'role',
    values: '"alert"',
    def: '—',
    meaning: 'a11y 必須、 screen reader が即座に announce',
  },
  {
    attr: 'aria-live',
    values: '"assertive" / "polite"',
    def: 'assertive (推奨)',
    meaning:
      'error は緊急性が高いため、assertive で割り込んで読み上げます（polite では即時通知されません）。',
  },
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: '5 tier convention、 inline error なら s、 page-blocking error なら l',
  },
] as const

const TOKENS = [
  {
    slot: 'background (gradient)',
    token: 'semantic-error-subtle 70% + brand-primary-subtle 30% (linear 135deg)',
  },
  {
    slot: 'border',
    token: 'semantic-error 35% mix surface-border (subtle 強調)',
  },
  { slot: 'icon color', token: 'color.semantic.error (assertive)' },
  { slot: 'title color', token: 'color.semantic.error-text (subtle bg 上で readable)' },
  { slot: 'reason text', token: 'color.text.secondary' },
  { slot: 'border-radius', token: 'radius.l (modal-tier surface)' },
  { slot: 'padding', token: 'spacing.xl (l-size: spacing.xl × 1.5)' },
  { slot: 'icon size', token: 'typography.icon.l (l-size: xl)' },
  { slot: 'gap', token: 'spacing.s (l-size: spacing.m)' },
] as const

const CODE = `<!-- Default (m) error boundary -->
<div class="creo-error-boundary" role="alert" aria-live="assertive">
  <span class="creo-error-boundary-icon" aria-hidden="true"></span>
  <h3 class="creo-error-boundary-title">Failed to load</h3>
  <p class="creo-error-boundary-reason">Network error: timeout</p>
  <div class="creo-error-boundary-actions">
    <button class="creo-btn" data-variant="primary">Retry</button>
  </div>
</div>

<!-- With technical detail (dev mode) -->
<div class="creo-error-boundary" role="alert" aria-live="assertive">
  ...
  <details class="creo-error-boundary-detail">
    <summary>Show technical detail</summary>
    <pre>Error: ECONNRESET\n  at ...</pre>
  </details>
  ...
</div>`

type ErrorBoundarySize = 's' | 'm' | 'l'

export default function ErrorBoundary() {
  return (
    <ComponentDoc
      title="Error boundary"
      lead={
        <>
          エラー状態を整える primitive です。semantic error 色（subtle bg + text）と brand identity
          （primary subtle + family border）の <strong>dual layer</strong> により、「壊れたが、まだ
          Creo の中にある」ことを表現します。純粋な error 色だけにすると匿名化してしまうため、brand
          layer を残すことで Creo ecosystem 内部の error であると認識できるようにしています。詳細は{' '}
          <A href="/foundations/principles">Principles</A> の原則 5（Multi-platform parity）と原則
          8（a11y baseline）を参照してください。
        </>
      }
      playgroundHint="playground error boundary の size / technical detail / title / reason を即時編集できます。"
      preview={
        <>
          <ErrorBoundaryLivePreview />
          <div class="docs-preview-row-label">Default (medium)</div>
          <div class="creo-error-boundary" role="alert" aria-live="assertive">
            <span class="creo-error-boundary-icon" aria-hidden="true">
              ⚠
            </span>
            <h3 class="creo-error-boundary-title">Failed to load memory</h3>
            <p class="creo-error-boundary-reason">
              Network error: connection timeout after 30s. Check your VPN connection or retry.
            </p>
            <details class="creo-error-boundary-detail">
              <summary>Show technical detail</summary>
              <pre>
                {
                  'Error: ECONNRESET\n  at SurrealDBConnection.connect()\n  at MemoryRepository.find()\n  ... 4 more frames'
                }
              </pre>
            </details>
            <div class="creo-error-boundary-actions">
              <button type="button" class="creo-btn" data-variant="primary">
                Retry
              </button>
              <button type="button" class="creo-btn" data-variant="secondary">
                Go back
              </button>
            </div>
          </div>

          <div class="docs-preview-row-label">Small (inline)</div>
          <div class="creo-error-boundary" data-size="s" role="alert" aria-live="polite">
            <span class="creo-error-boundary-icon" aria-hidden="true">
              ⚠
            </span>
            <h3 class="creo-error-boundary-title">Failed to save</h3>
            <p class="creo-error-boundary-reason">Try again in a moment.</p>
            <div class="creo-error-boundary-actions">
              <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                Retry
              </button>
            </div>
          </div>

          <div class="docs-preview-row-label">Large (page-blocking)</div>
          <div class="creo-error-boundary" data-size="l" role="alert" aria-live="assertive">
            <span class="creo-error-boundary-icon" aria-hidden="true">
              ✕
            </span>
            <h3 class="creo-error-boundary-title">Application crashed</h3>
            <p class="creo-error-boundary-reason">
              Unrecoverable error. Reload the page to recover, or report this incident to the
              support team.
            </p>
            <div class="creo-error-boundary-actions">
              <button type="button" class="creo-btn" data-variant="primary" data-size="l">
                Reload
              </button>
              <button type="button" class="creo-btn" data-variant="secondary" data-size="l">
                Report
              </button>
            </div>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          <code>role="alert"</code> は必須です。screen reader が即座に announce します。
        </>,
        <>
          <code>aria-live="assertive"</code>（default）— error は緊急性が高いため、polite
          だと読み上げが遅延します。inline で軽く retry できる error には{' '}
          <code>aria-live="polite"</code> も使えます。
        </>,
        <>
          retry button は keyboard で到達可能にします（<code>creo-btn</code> の{' '}
          <code>:focus-visible</code> policy が適用されます。詳細は{' '}
          <A href="/foundations/focus-ring">Focus Ring</A> を参照してください）。
        </>,
        <>
          technical detail は折りたたみ（<code>&lt;details&gt;</code>
          ）にして初期状態では閉じ、dev mode のみ開くようにします。
        </>,
        'color contrast は semantic-error-text が semantic-error-subtle bg 上で WCAG AAA を確保しています（全 8 theme 共通）。',
      ]}
      afterAccessibility={
        <DocSection title="設計規約">
          <ul class="docs-bullet-list">
            <li>
              <strong>Dual layer aesthetic</strong> — semantic error（assertive）と brand identity
              （whisper）の組み合わせで「壊れたが、まだ Creo」であることを表現します。
            </li>
            <li>
              <strong>Recovery affordance 必須</strong> — error の表示だけでなく、retry / reload /
              report の CTA を用意し、user が次の action を取れる状態に戻せるようにします。
            </li>
            <li>
              <strong>Reason は読みやすく</strong> — technical detail は detail
              内の折りたたみ領域に隔離し、一次的な理由は user 向けの言葉で読みやすく伝えます。
            </li>
            <li>
              inline error と page-blocking error を size で明確に区別します（s / m / l = inline /
              default / blocking）。
            </li>
          </ul>
        </DocSection>
      }
      codeTitle="使い方"
      code={CODE}
    />
  )
}

function ErrorBoundaryLivePreview() {
  const [size, setSize] = createSignal<ErrorBoundarySize>('m')
  const [showDetail, setShowDetail] = createSignal(true)
  const [title, setTitle] = createSignal('Failed to load memory')
  const [reason, setReason] = createSignal(
    'Network error: connection timeout after 30s. Check your VPN connection or retry.',
  )

  const binders = [
    bind({
      target: signalTarget('error-boundary.size', size, (v) => setSize(v as ErrorBoundarySize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'error-boundary', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('error-boundary.detail', showDetail, setShowDetail),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'error-boundary', label: 'Technical detail', order: 2 },
    }),
    bind({
      target: signalTarget('error-boundary.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('error-boundary.reason', reason, setReason),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Reason', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'error-boundary-live-preview' })

  return (
    <EditorPlayground>
      <div
        ref={selectable}
        class="creo-error-boundary"
        data-size={size()}
        role="alert"
        aria-live="assertive"
      >
        <span class="creo-error-boundary-icon" aria-hidden="true">
          ⚠
        </span>
        <h3 class="creo-error-boundary-title">{title()}</h3>
        <p class="creo-error-boundary-reason">{reason()}</p>
        <Show when={showDetail()}>
          <details class="creo-error-boundary-detail">
            <summary>Show technical detail</summary>
            <pre>
              {
                'Error: ECONNRESET\n  at SurrealDBConnection.connect()\n  at MemoryRepository.find()\n  ... 4 more frames'
              }
            </pre>
          </details>
        </Show>
        <div class="creo-error-boundary-actions">
          <button type="button" class="creo-btn" data-variant="primary">
            Retry
          </button>
          <button type="button" class="creo-btn" data-variant="secondary">
            Go back
          </button>
        </div>
      </div>
    </EditorPlayground>
  )
}
