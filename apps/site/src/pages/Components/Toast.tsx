import {
  CUButton,
  CUToast,
  type CUToastPlacement,
  CUToastRegion,
  type CUToastVariant,
  createToaster,
} from '@chronista-club/creo-ui/controls'
import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-placement / placement',
    values:
      'top-right (default) / top-left / top-center / bottom-right / bottom-left / bottom-center',
    def: 'top-right',
    meaning: 'CUToastRegion の画面端出現位置（既定で document.body へ Portal 描画）',
  },
  {
    attr: 'data-variant / variant',
    values: 'neutral (default) / info / success / warning / error',
    def: 'neutral',
    meaning: 'icon + border アクセント色のセマンティック表現',
  },
  {
    attr: 'role="status" / "alert"',
    values: 'WAI-ARIA (自動付与)',
    def: '自動',
    meaning:
      'CUToast が variant に応じて status (neutral/info/success) と alert (warning/error) を自動選択',
  },
  {
    attr: 'createToaster({ defaultDuration, maxToasts })',
    values: '4000ms / 5 件 (既定)',
    def: '—',
    meaning: 'ホバー／フォーカス中の一時停止・同一 ID の in-place 更新・上限退去を備えたストア',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface + elevation.3' },
  { slot: 'border', token: 'color.surface.border 1px (semantic 時は 1.5px)' },
  { slot: 'icon (semantic)', token: 'color.semantic.{info/success/warning/error}' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'padding', token: 'spacing.s × spacing.m' },
  { slot: 'gap (icon + content)', token: 'spacing.s' },
  { slot: 'region padding', token: 'spacing.m (画面端からの距離)' },
  { slot: 'max-width', token: '420px' },
] as const

const SOLID_CODE = `import {
  CUButton,
  CUToast,
  CUToastRegion,
  createToaster,
} from '@chronista-club/creo-ui/controls'

// アプリまたは画面スコープで toaster を作成（コンポーネント外からも push 可能）
const toaster = createToaster({ defaultDuration: 4000, maxToasts: 5 })

// ルートに 1 つ置くだけで document.body へ Portal 描画（ホバー／フォーカスで自動消去を一時停止）
<CUToastRegion toaster={toaster} placement="bottom-right" disposeOnUnmount />

// 各種通知の発火
toaster.success('トークン変更を保存しました', { title: 'Saved' })
toaster.error('接続に失敗しました', {
  title: 'Connection Error',
  duration: null, // 手動で閉じるまで維持
  action: <CUButton size="s" variant="secondary" onClick={retry}>再試行</CUButton>,
})

// 同一 ID 指定で進行中トーストを完了トーストへ in-place 更新
toaster.info('同期しています…', { id: 'sync-job', duration: null })
toaster.push({ id: 'sync-job', variant: 'success', title: '完了', description: '12 テーマを同期しました' })`

const CODE = `<!-- Region (1 placement = 1 region、通常 portal で body 直下) -->
<section class="creo-toast-region" data-placement="top-right" aria-label="通知">
  <div class="creo-toast" data-variant="success" role="status">
    <span class="creo-toast-icon" aria-hidden="true">✓</span>
    <div class="creo-toast-content">
      <strong>Saved</strong>
      <span>設定が保存されました</span>
    </div>
    <button type="button" class="creo-toast-close" aria-label="閉じる">✕</button>
  </div>
</section>`

export default function Toast() {
  const toaster = createToaster({ defaultDuration: 4000, maxToasts: 4 })
  const [placement, setPlacement] = createSignal<CUToastPlacement>('bottom-right')

  return (
    <ComponentDoc
      title="Toast"
      lead={
        <>
          操作の完了フィードバックや非ブロッキングなエラーを画面端へ一時表示する通知 UI です。{' '}
          <code>@chronista-club/creo-ui/controls</code> の <code>createToaster</code> ＋{' '}
          <code>&lt;CUToastRegion&gt;</code> により、Portal 描画・severity 別{' '}
          <code>role="status" | "alert"</code>{' '}
          自動付与・ホバー／フォーカス中の自動消去タイマー一時停止・同一 ID の in-place
          更新を標準提供します。
        </>
      }
      playgroundHint="playground toast の variant / icon / close button / title / message を即時編集できます。"
      preview={
        <>
          <ToastLivePreview />

          <PreviewGroup label="Live Portal Toaster (クリックで画面端に発火・ホバー中は消去一時停止)">
            <CUButton
              size="s"
              variant="primary"
              onClick={() => toaster.success('テーマ設定を保存しました。', { title: 'Saved' })}
            >
              Push Success
            </CUButton>
            <CUButton
              size="s"
              variant="secondary"
              onClick={() =>
                toaster.info('バックグラウンドでインデックスを更新中です。', { title: 'Indexing' })
              }
            >
              Push Info
            </CUButton>
            <CUButton
              size="s"
              variant="outline"
              onClick={() =>
                toaster.warning('ネットワーク遅延を検出しました。', { title: 'Latency' })
              }
            >
              Push Warning
            </CUButton>
            <CUButton
              size="s"
              variant="danger"
              onClick={() =>
                toaster.error('保存に失敗しました。再試行してください。', {
                  title: 'Save Failed',
                  duration: 6000,
                })
              }
            >
              Push Error
            </CUButton>
            <CUButton
              size="s"
              variant="ghost"
              onClick={() =>
                setPlacement((p) => (p === 'bottom-right' ? 'top-right' : 'bottom-right'))
              }
            >
              Placement: {placement()}
            </CUButton>
          </PreviewGroup>

          <CUToastRegion toaster={toaster} placement={placement()} disposeOnUnmount />

          <div class="docs-preview-row-label">
            5 variants (<code>&lt;CUToast /&gt;</code> inline showcase)
          </div>
          <div
            class="cu-col cu-gap-s docs-preview-stack"
            style={{ 'max-width': '420px', gap: 'var(--spacing-s)' }}
          >
            <CUToast
              variant="neutral"
              title="Note"
              description="下書きを自動保存しました。"
              closable
            />
            <CUToast
              variant="info"
              title="Info"
              description="新しいテーマトークンが利用可能です。"
              closable
            />
            <CUToast
              variant="success"
              title="Saved"
              description="設定が保存されました。"
              closable
            />
            <CUToast variant="warning" title="Heads up" description="接続が不安定です。" closable />
            <CUToast
              variant="error"
              title="Error"
              description="保存に失敗しました。再試行してください。"
              closable
            />
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <>
          <section>
            <h2 class="docs-section-title">
              SolidJS API — <code>createToaster</code> &amp; <code>&lt;CUToastRegion&gt;</code>
            </h2>
            <p class="docs-page-lead">
              <code>createToaster()</code> は Solid
              コンポーネントの内外どちらからでも呼べる軽量ストアです。ルート付近に{' '}
              <code>&lt;CUToastRegion toaster=&#123;toaster&#125; /&gt;</code> を 1 つ配置すると、
              <code>toast.id</code> 基準で既存の DOM を再マウントせずにスタックを管理します。
            </p>
            <CodeBlock code={SOLID_CODE} />
          </section>
          <DocSection title="Toast vs Alert vs Dialog">
            <ul class="docs-bullet-list">
              <li>
                <strong>Toast</strong> —
                時間で消える軽いフィードバックで、ユーザーの即時対応を強制しません。
              </li>
              <li>
                <strong>Alert</strong> —
                永続するページ内バナーで、ユーザーが閉じるか解消するまで残ります。
              </li>
              <li>
                <strong>Dialog</strong> —
                モーダルでユーザーの注意を引き受けます。削除確認などの重要決定に使います。
              </li>
            </ul>
          </DocSection>
        </>
      }
      accessibility={[
        <>
          <code>&lt;CUToast&gt;</code> は severity に応じて <code>role="status"</code>（
          <code>neutral</code> / <code>info</code> / <code>success</code>）と{' '}
          <code>role="alert"</code>（<code>warning</code> / <code>error</code>）を自動設定します。
        </>,
        <>
          アイコンは <code>aria-hidden="true"</code>{' '}
          とし、必ずテキストと併記します（色だけで意味を伝えません）。
        </>,
        <>
          <code>&lt;CUToastRegion&gt;</code>{' '}
          はポインタホバー中およびキーボードフォーカス中、該当トーストの自動消去タイマーを残り時間を保ったまま一時停止します。
        </>,
        '上限数（既定 5 件）を超えた場合は古いトーストから順に退去し、画面を覆い尽くさないようにします。',
      ]}
      code={CODE}
    />
  )
}

function ToastLivePreview() {
  const [variant, setVariant] = createSignal<CUToastVariant>('success')
  const [showIcon, setShowIcon] = createSignal(true)
  const [showClose, setShowClose] = createSignal(true)
  const [title, setTitle] = createSignal('Saved')
  const [message, setMessage] = createSignal('設定が保存されました。')

  const binders = [
    bind({
      target: signalTarget('toast.variant', variant, (v) => setVariant(v as CUToastVariant)),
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
      <CUToast
        ref={selectable}
        variant={variant()}
        icon={showIcon() ? undefined : false}
        closable={showClose()}
        title={title()}
        description={message()}
        style={{ width: '100%', 'max-width': '420px' }}
      />
    </EditorPlayground>
  )
}
