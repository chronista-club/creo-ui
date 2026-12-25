import {
  CUButton,
  CUDialog,
  CUDialogBody,
  CUDialogClose,
  CUDialogFooter,
  CUDialogHeader,
  type CUDialogSize,
  CUDialogTitle,
  type CUDialogVariant,
} from '@chronista-club/creo-ui/controls'
import {
  bind,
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
    attr: 'data-size / size',
    values: 's / m / l',
    def: 'm',
    meaning: 'dialog max-width (320 / 480 / 720 px)',
  },
  {
    attr: 'data-variant / variant',
    values: 'default / destructive',
    def: 'default',
    meaning: 'destructive はタイトルに error 色ヒントを与えます',
  },
  {
    attr: 'open / onOpenChange (Solid)',
    values: 'boolean / (open, reason) => void',
    def: '—',
    meaning: 'showModal() / close() 同期、Controlled 時の Esc 勝手クローズ防止、閉じた要因の通知',
  },
  {
    attr: 'restoreFocus / closeOnBackdropClick',
    values: 'boolean',
    def: 'true',
    meaning: '閉じた後のトリガー要素への自動フォーカス復帰と ::backdrop 座標ガード付きクリック閉じ',
  },
] as const

const TOKENS = [
  { slot: 'backdrop', token: 'color.surface.scrim-modal (::backdrop + blur)' },
  { slot: 'dialog bg', token: 'color.surface.surface' },
  { slot: 'border', token: 'color.surface.border 1px' },
  { slot: 'border-radius', token: 'radius.l' },
  { slot: 'shadow', token: 'elevation.3' },
  { slot: 'max-width', token: '320 / 480 / 720 px (s/m/l)' },
  { slot: 'padding', token: 'spacing.m (body) / spacing.s × spacing.m (header/footer)' },
  { slot: 'gap (footer actions)', token: 'layout.gap.tight' },
  { slot: 'title color (destructive)', token: 'color.semantic.error' },
] as const

const SOLID_CODE = `import {
  CUButton,
  CUDialog,
  CUDialogHeader,
  CUDialogTitle,
  CUDialogClose,
  CUDialogBody,
  CUDialogFooter,
} from '@chronista-club/creo-ui/controls'

const [open, setOpen] = createSignal(false)

// 1) 宣言的 props — aria-labelledby / aria-describedby 自動結線 + 閉じた後トリガーへフォーカス復帰
<CUButton onClick={() => setOpen(true)}>削除の確認を開く</CUButton>
<CUDialog
  open={open()}
  onOpenChange={setOpen}
  variant="destructive"
  title="全データを削除しますか？"
  description="全 memories / atlas / settings が完全に消去されます。復旧はできません。"
  footer={
    <>
      <CUButton variant="secondary" autofocus onClick={() => setOpen(false)}>キャンセル</CUButton>
      <CUButton variant="danger" onClick={() => setOpen(false)}>永久削除</CUButton>
    </>
  }
/>

// 2) Compound 構成 — 自由なヘッダ・フォーム組み込み（保存中は closeOnEscape={false} 等も制御可）
<CUDialog open={editing()} onOpenChange={setEditing} size="l">
  <CUDialogHeader>
    <CUDialogTitle>テーマメタデータの編集</CUDialogTitle>
    <CUDialogClose />
  </CUDialogHeader>
  <CUDialogBody describe>...</CUDialogBody>
  <CUDialogFooter>...</CUDialogFooter>
</CUDialog>`

const CODE = `<dialog class="creo-dialog" data-size="m" id="confirm-dlg">
  <header class="creo-dialog-header">
    <h2 class="creo-dialog-title">削除の確認</h2>
    <button type="button" class="creo-dialog-close" aria-label="閉じる">✕</button>
  </header>
  <div class="creo-dialog-body">
    <p>この項目を削除します。取り消せません。</p>
  </div>
  <footer class="creo-dialog-footer">
    <button type="button" class="creo-btn" data-variant="secondary" autofocus>キャンセル</button>
    <button type="button" class="creo-btn" data-variant="primary">削除</button>
  </footer>
</dialog>`

export default function Dialog() {
  const [defaultOpen, setDefaultOpen] = createSignal(false)
  const [destructiveOpen, setDestructiveOpen] = createSignal(false)
  const [lastCloseReason, setLastCloseReason] = createSignal<string>('—')

  return (
    <ComponentDoc
      title="Dialog"
      lead={
        <>
          ユーザーの注意を一時的に引き受け、重要な決定（削除確認 / 重要な設定入力 / destructive
          action）を求めるモーダル UI です。native の <code>&lt;dialog&gt;</code> を土台にしつつ、{' '}
          <code>@chronista-club/creo-ui/controls</code> の <code>&lt;CUDialog&gt;</code> が{' '}
          <code>showModal()</code> / <code>close()</code>{' '}
          同期・トリガーへのフォーカス復帰・Controlled 時の <code>Esc</code> 乖離防止・
          <code>aria-labelledby</code> / <code>aria-describedby</code> 自動結線を担います。
        </>
      }
      playgroundHint={
        <>
          playground dialog の size / variant / title / body を即時編集できます（playground は{' '}
          <code>modal=&#123;false&#125;</code>{' '}
          のインライン表示で、真のモーダルは下のボタンから試せます）。
        </>
      }
      preview={
        <>
          <DialogLivePreview />
          <PreviewGroup label="Open as modal (<CUDialog>)">
            <CUButton variant="primary" onClick={() => setDefaultOpen(true)}>
              Open default
            </CUButton>
            <CUButton variant="secondary" onClick={() => setDestructiveOpen(true)}>
              Open destructive
            </CUButton>
          </PreviewGroup>
          <p class="docs-page-helper">
            直近のクローズ要因: <code>{lastCloseReason()}</code>（<code>close-button</code> /{' '}
            <code>escape</code> / <code>backdrop</code>{' '}
            のいずれで閉じても開いたボタンへフォーカスが戻ります）。
          </p>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <section>
          <h2 class="docs-section-title">
            SolidJS API — <code>&lt;CUDialog&gt;</code> (
            <code>@chronista-club/creo-ui/controls</code>)
          </h2>
          <p class="docs-page-lead">
            <code>title</code> / <code>description</code> / <code>footer</code> を渡す宣言的記法と、{' '}
            <code>&lt;CUDialogHeader&gt;</code>・<code>&lt;CUDialogTitle&gt;</code>・
            <code>&lt;CUDialogBody&gt;</code>・<code>&lt;CUDialogFooter&gt;</code>・
            <code>&lt;CUDialogClose&gt;</code> を組み合わせる Compound 記法の両方に対応しています。
          </p>
          <CodeBlock code={SOLID_CODE} />
        </section>
      }
      accessibility={[
        <>
          native の <code>&lt;dialog&gt;</code> + <code>showModal()</code> により、focus trap / Esc
          close / <code>role="dialog"</code> + <code>aria-modal="true"</code>{' '}
          がブラウザで自動付与されます。
        </>,
        <>
          <code>&lt;CUDialog&gt;</code> はタイトルと本文（<code>description</code> または{' '}
          <code>&lt;CUDialogBody describe&gt;</code>）が存在するときだけ一意 ID で{' '}
          <code>aria-labelledby</code> / <code>aria-describedby</code> を自動結線します。
        </>,
        <>
          閉じた際（および unmount 時）に開く直前のトリガー要素へ自動でフォーカスを戻します（
          <code>restoreFocus</code> 既定 <code>true</code>）。
        </>,
        <>
          destructive action では誤操作防止のため、<code>autofocus</code> を{' '}
          <strong>キャンセル</strong> ボタンに置きます。
        </>,
      ]}
      doList={[
        'ユーザーの注意を引きたい重要な判断に限定して使います。',
        'destructive な確認ではタイトルで主旨を明確にし、メッセージで結果を明示します。',
        'body の内容は短く（3〜4 行以内）まとめます。',
        'Esc キーや背景クリックで安全にキャンセルできる設計を基本にします。',
      ]}
      dontList={[
        'dialog の中に別の dialog を重ねないでください（stack が混乱します）。',
        '逃げ道（キャンセル / 閉じる操作）のないモーダルでユーザーを閉じ込めないでください。',
        '軽い完了通知に Dialog を使わないでください（Toast を使います）。',
      ]}
    >
      <CUDialog
        open={defaultOpen()}
        onOpenChange={(next, reason) => {
          if (!next) setLastCloseReason(reason)
          setDefaultOpen(next)
        }}
        size="m"
        title="削除の確認"
        description="この項目を削除します。この操作は取り消せません。"
        footer={
          <>
            <CUButton
              variant="secondary"
              autofocus
              onClick={() => {
                setLastCloseReason('cancel-action')
                setDefaultOpen(false)
              }}
            >
              キャンセル
            </CUButton>
            <CUButton
              variant="primary"
              onClick={() => {
                setLastCloseReason('confirm-action')
                setDefaultOpen(false)
              }}
            >
              削除
            </CUButton>
          </>
        }
      />

      <CUDialog
        open={destructiveOpen()}
        onOpenChange={(next, reason) => {
          if (!next) setLastCloseReason(reason)
          setDestructiveOpen(next)
        }}
        variant="destructive"
      >
        <CUDialogHeader>
          <CUDialogTitle>全データを削除しますか?</CUDialogTitle>
          <CUDialogClose />
        </CUDialogHeader>
        <CUDialogBody describe>
          <p>全 memories / atlas / settings が完全に消去されます。復旧はできません。</p>
        </CUDialogBody>
        <CUDialogFooter>
          <CUButton
            variant="secondary"
            autofocus
            onClick={() => {
              setLastCloseReason('cancel-action')
              setDestructiveOpen(false)
            }}
          >
            キャンセル
          </CUButton>
          <CUButton
            variant="danger"
            onClick={() => {
              setLastCloseReason('destructive-confirm')
              setDestructiveOpen(false)
            }}
          >
            永久削除
          </CUButton>
        </CUDialogFooter>
      </CUDialog>

      <DocSection title="HTML / CSS Structure">
        <CodeBlock code={CODE} />
      </DocSection>
    </ComponentDoc>
  )
}

function DialogLivePreview() {
  const [size, setSize] = createSignal<CUDialogSize>('m')
  const [variant, setVariant] = createSignal<CUDialogVariant>('default')
  const [title, setTitle] = createSignal('削除の確認')
  const [body, setBody] = createSignal('この項目を削除します。この操作は取り消せません。')

  const binders = [
    bind({
      target: signalTarget('dialog.size', size, (v) => setSize(v as CUDialogSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'dialog', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('dialog.variant', variant, (v) => setVariant(v as CUDialogVariant)),
      control: select(['default', 'destructive'] as const),
      placement: { semantic: 'tool', group: 'dialog', label: 'Variant', order: 2 },
    }),
    bind({
      target: signalTarget('dialog.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('dialog.body', body, setBody),
      control: string('textarea'),
      placement: { semantic: 'tool', group: 'content', label: 'Body', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'dialog-live-preview' })

  return (
    <EditorPlayground>
      <CUDialog
        ref={selectable}
        open
        modal={false}
        size={size()}
        variant={variant()}
        title={title()}
        description={body()}
        showCloseButton={false}
        style={{ position: 'static', margin: 0 }}
        footer={
          <>
            <CUButton variant="secondary">キャンセル</CUButton>
            <CUButton variant={variant() === 'destructive' ? 'danger' : 'primary'}>
              {variant() === 'destructive' ? '永久削除' : 'OK'}
            </CUButton>
          </>
        }
      />
    </EditorPlayground>
  )
}
