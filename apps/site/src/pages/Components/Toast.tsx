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

const PROPS = [
  {
    attr: 'data-placement (on .creo-toast-region)',
    values:
      'top-right (default) / top-left / top-center / bottom-right / bottom-left / bottom-center',
    def: 'top-right',
    meaning: 'toast 集合の出現位置、 region 1 つで 1 placement',
  },
  {
    attr: 'data-variant (on .creo-toast)',
    values: 'info / success / warning / error / neutral',
    def: 'neutral',
    meaning: 'icon + accent 色の semantic hint',
  },
  {
    attr: 'role="status" / "alert"',
    values: 'WAI-ARIA',
    def: '—',
    meaning: 'severity に応じて — info/success → status、 warning/error → alert',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface + shadow.l' },
  { slot: 'border', token: 'color.surface.border 1px' },
  { slot: 'icon (semantic)', token: 'color.semantic.{info/success/warning/error}' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'padding', token: 'spacing.s × spacing.m' },
  { slot: 'gap (icon + content)', token: 'spacing.s' },
  { slot: 'region offset', token: 'spacing.l (画面端からの距離)' },
  { slot: 'max-width', token: '420px (適切な readability)' },
] as const

const CODE = `<!-- Region (1 placement = 1 region、 通常 portal で body 直下) -->
<div class="creo-toast-region" data-placement="top-right">

  <!-- Toast (success) -->
  <div class="creo-toast" data-variant="success" role="status">
    <span class="creo-toast-icon" aria-hidden="true">✓</span>
    <div class="creo-toast-content">
      <strong>Saved:</strong> 設定が保存されました
    </div>
    <button type="button" class="creo-toast-close" aria-label="閉じる">✕</button>
  </div>

  <!-- Toast (error、 即時通知) -->
  <div class="creo-toast" data-variant="error" role="alert">
    <span class="creo-toast-icon" aria-hidden="true">✕</span>
    <div class="creo-toast-content">
      <strong>Error:</strong> 接続失敗
    </div>
    <button type="button" class="creo-toast-close" aria-label="閉じる">✕</button>
  </div>

</div>`

type ToastVariant = 'neutral' | 'info' | 'success' | 'warning' | 'error'

const TOAST_ICONS: Record<ToastVariant, string> = {
  neutral: '•',
  info: 'ℹ',
  success: '✓',
  warning: '⚠',
  error: '✕',
}

export default function Toast() {
  return (
    <ComponentDoc
      title="Toast"
      lead='時間で消える transient notification (3-5 秒) で、successful action の feedback や non-blocking error 等に使います。portal で画面端に出現し、6 placement から選択できます。Alert (永続) と異なり "見逃しても良い" 軽い情報向けであり、重要決定には Dialog を使います。'
      playgroundHint="playground toast の variant / icon / close button / title / message を即時編集できます。"
      preview={
        <>
          <ToastLivePreview />
          <div class="docs-preview-row-label">5 variants (inline showcase、 真の portal は別)</div>
          <div
            class="cu-col cu-gap-s docs-preview-stack"
            style={{ 'max-width': '420px', gap: 'var(--spacing-s)' }}
          >
            <div class="creo-toast" data-variant="info" role="status">
              <span class="creo-toast-icon" aria-hidden="true">
                ℹ
              </span>
              <div class="creo-toast-content">
                <strong>Info:</strong> Tokens v0.14.0 がリリースされました。
              </div>
              <button type="button" class="creo-toast-close" aria-label="閉じる">
                ✕
              </button>
            </div>
            <div class="creo-toast" data-variant="success" role="status">
              <span class="creo-toast-icon" aria-hidden="true">
                ✓
              </span>
              <div class="creo-toast-content">
                <strong>Saved:</strong> 設定が保存されました。
              </div>
              <button type="button" class="creo-toast-close" aria-label="閉じる">
                ✕
              </button>
            </div>
            <div class="creo-toast" data-variant="warning" role="alert">
              <span class="creo-toast-icon" aria-hidden="true">
                ⚠
              </span>
              <div class="creo-toast-content">
                <strong>Heads up:</strong> 接続が不安定です。
              </div>
              <button type="button" class="creo-toast-close" aria-label="閉じる">
                ✕
              </button>
            </div>
            <div class="creo-toast" data-variant="error" role="alert">
              <span class="creo-toast-icon" aria-hidden="true">
                ✕
              </span>
              <div class="creo-toast-content">
                <strong>Error:</strong> 保存に失敗しました。 再試行してください。
              </div>
              <button type="button" class="creo-toast-close" aria-label="閉じる">
                ✕
              </button>
            </div>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Toast vs Alert vs Dialog">
          <ul class="docs-bullet-list">
            <li>
              <strong>Toast</strong> — 時間で消える軽い feedback で、user 対応は不要です (見逃しても
              OK)。
            </li>
            <li>
              <strong>Alert</strong> — 永続する page 内 banner で、user が dismiss
              するまで残ります。
            </li>
            <li>
              <strong>Dialog</strong> — modal で user 注意を hijack します。重要決定 (削除確認等)
              に使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          severity に応じた role を設定します: <code>status</code> (info/success、polite) /{' '}
          <code>alert</code> (warning/error、即時)。
        </>,
        <>
          icon は <code>aria-hidden</code> とし、text と必ず併記します (色 only NG)。
        </>,
        <>
          close button には <code>aria-label="閉じる"</code> が必須です (icon-only)。
        </>,
        'auto-dismiss 時間は user dismiss を妨げないようにします (hover で pause、focus 中は extend)。',
        '多 stack 時 (3+) は old toast 上に新規 stack し、古いものを fade-out します。',
      ]}
      code={CODE}
    />
  )
}

function ToastLivePreview() {
  const [variant, setVariant] = createSignal<ToastVariant>('success')
  const [showIcon, setShowIcon] = createSignal(true)
  const [showClose, setShowClose] = createSignal(true)
  const [title, setTitle] = createSignal('Saved:')
  const [message, setMessage] = createSignal('設定が保存されました。')

  const binders = [
    bind({
      target: signalTarget('toast.variant', variant, (v) => setVariant(v as ToastVariant)),
      control: select(['neutral', 'info', 'success', 'warning', 'error'] as const),
      placement: { semantic: 'tool', group: 'toast', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('toast.showIcon', showIcon, setShowIcon),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'toast', label: 'Icon', order: 2 },
    }),
    bind({
      target: signalTarget('toast.showClose', showClose, setShowClose),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'toast', label: 'Close button', order: 3 },
    }),
    bind({
      target: signalTarget('toast.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('toast.message', message, setMessage),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Message', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'toast-live-preview' })

  return (
    <EditorPlayground>
      <div
        class="creo-toast"
        data-variant={variant()}
        role={variant() === 'warning' || variant() === 'error' ? 'alert' : 'status'}
        style={{ width: '100%', 'max-width': '420px' }}
        ref={selectable}
      >
        <Show when={showIcon()}>
          <span class="creo-toast-icon" aria-hidden="true">
            {TOAST_ICONS[variant()]}
          </span>
        </Show>
        <div class="creo-toast-content">
          <strong>{title()}</strong> {message()}
        </div>
        <Show when={showClose()}>
          <button type="button" class="creo-toast-close" aria-label="閉じる">
            ✕
          </button>
        </Show>
      </div>
    </EditorPlayground>
  )
}
