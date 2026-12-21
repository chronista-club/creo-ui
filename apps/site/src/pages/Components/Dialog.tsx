import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import type { JSX } from '@solidjs/web'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'dialog max-width (320 / 480 / 720 px)',
  },
  {
    attr: 'data-variant',
    values: 'default / destructive',
    def: 'default',
    meaning: 'destructive は title/actions に error 色 hint',
  },
] as const

const TOKENS = [
  { slot: 'backdrop', token: 'rgba(0,0,0,0.5) (::backdrop)' },
  { slot: 'dialog bg', token: 'color.surface.surface' },
  { slot: 'border', token: 'color.surface.border 1px' },
  { slot: 'border-radius', token: 'radius.l (22px)' },
  { slot: 'shadow', token: 'shadow.l' },
  { slot: 'max-width', token: '320 / 480 / 720 px (s/m/l)' },
  { slot: 'padding', token: 'spacing.m (body) / spacing.s spacing.m (header/footer)' },
  { slot: 'gap (footer actions)', token: 'layout.gap.tight' },
  { slot: 'title color (destructive)', token: 'color.semantic.error' },
] as const

const CODE = `<dialog class="creo-dialog" data-size="m" id="confirm-dlg">
  <header class="creo-dialog-header">
    <h2 class="creo-dialog-title">削除の確認</h2>
    <button type="button" class="creo-btn" data-variant="ghost" data-size="s" aria-label="閉じる">✕</button>
  </header>
  <div class="creo-dialog-body">
    <p>この項目を削除します。 取り消せません。</p>
  </div>
  <footer class="creo-dialog-footer">
    <button type="button" class="creo-btn" data-variant="secondary" autofocus>キャンセル</button>
    <button type="button" class="creo-btn" data-variant="primary">削除</button>
  </footer>
</dialog>

<script>
  document.getElementById('confirm-dlg').showModal()
</script>`

type DialogSize = 's' | 'm' | 'l'
type DialogVariant = 'default' | 'destructive'

export default function Dialog() {
  const [defaultDlg, setDefaultDlg] = createSignal<HTMLDialogElement | null>(null)
  const [destructiveDlg, setDestructiveDlg] = createSignal<HTMLDialogElement | null>(null)

  const openDefault: JSX.EventHandler<HTMLButtonElement, MouseEvent> = () => {
    defaultDlg()?.showModal()
  }
  const openDestructive: JSX.EventHandler<HTMLButtonElement, MouseEvent> = () => {
    destructiveDlg()?.showModal()
  }

  return (
    <ComponentDoc
      title="Dialog"
      lead={
        <>
          User の注意を一時的に引き受け、重要な決定（削除確認 / 重要な入力 / destructive action）
          を求める overlay UI です。native の <code>&lt;dialog&gt;</code> を採用しており、
          <code>showModal()</code> によって focus trap・backdrop・Esc close を browser
          に任せられます。
        </>
      }
      playgroundHint={
        <>
          playground dialog の size / variant / title / body を即時編集できます（playground は
          inline <code>&lt;dialog open&gt;</code> 表示で、真の modal は下の Open
          ボタンから試せます）。
        </>
      }
      preview={
        <>
          <DialogLivePreview />
          <PreviewGroup label="Open as modal">
            <button type="button" class="creo-btn" data-variant="primary" onClick={openDefault}>
              Open default
            </button>
            <button
              type="button"
              class="creo-btn"
              data-variant="secondary"
              onClick={openDestructive}
            >
              Open destructive
            </button>
          </PreviewGroup>
          <p class="docs-page-helper">
            modal は body 中央に出現し、backdrop / Esc / focus trap は browser native
            で動作します。開いたらキャンセルまたは primary action で閉じることができます。
          </p>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          native の <code>&lt;dialog&gt;</code> + <code>showModal()</code> により、focus trap / Esc
          close / <code>role="dialog"</code> + <code>aria-modal="true"</code> が{' '}
          <strong>browser で自動付与</strong>されます。
        </>,
        <>
          title には <code>aria-labelledby</code>、body の説明には <code>aria-describedby</code>{' '}
          を関連付けます。
        </>,
        <>
          icon button を close button として使う場合は、<code>aria-label="閉じる"</code>{' '}
          の指定が必須です。
        </>,
        <>
          destructive action では誤タップ防止のため、<code>autofocus</code> を{' '}
          <strong>cancel</strong> ボタンに置きます。
        </>,
      ]}
      doList={[
        'ユーザーの注意を引きたい時だけ使います（頻繁に出すと操作の妨げになります）。',
        'destructive な確認ではタイトルで主旨を明確にし、メッセージで結果を明示します。',
        'body の内容は短く（3〜4 行以内）まとめます。',
        'Esc キーでキャンセルになる挙動を前提に設計します。',
      ]}
      dontList={[
        'dialog の中に別の dialog を重ねないでください（stack が混乱します）。',
        'close ボタンなしで modal を表示しないでください（必ず逃げ道が必要です）。',
        'dialog 内で重要な永続データを保持しないでください（キャンセルで消える前提で扱います）。',
      ]}
    >
      <dialog
        class="creo-dialog"
        data-size="m"
        ref={setDefaultDlg}
        aria-labelledby="dialog-default-title"
        aria-describedby="dialog-default-body"
      >
        <header class="creo-dialog-header">
          <h2 class="creo-dialog-title" id="dialog-default-title">
            削除の確認
          </h2>
          <button
            type="button"
            class="creo-btn"
            data-variant="ghost"
            data-size="s"
            aria-label="閉じる"
            onClick={() => defaultDlg()?.close()}
          >
            ✕
          </button>
        </header>
        <div class="creo-dialog-body" id="dialog-default-body">
          <p>この項目を削除します。この操作は取り消せません。</p>
        </div>
        <footer class="creo-dialog-footer">
          <button
            type="button"
            class="creo-btn"
            data-variant="secondary"
            autofocus
            onClick={() => defaultDlg()?.close()}
          >
            キャンセル
          </button>
          <button
            type="button"
            class="creo-btn"
            data-variant="primary"
            onClick={() => defaultDlg()?.close()}
          >
            削除
          </button>
        </footer>
      </dialog>

      <dialog class="creo-dialog" data-variant="destructive" ref={setDestructiveDlg}>
        <header class="creo-dialog-header">
          <h2 class="creo-dialog-title">全データを削除しますか?</h2>
        </header>
        <div class="creo-dialog-body">
          <p>全 memories / atlas / settings が完全に消去されます。復旧はできません。</p>
        </div>
        <footer class="creo-dialog-footer">
          <button
            type="button"
            class="creo-btn"
            data-variant="secondary"
            autofocus
            onClick={() => destructiveDlg()?.close()}
          >
            キャンセル
          </button>
          <button
            type="button"
            class="creo-btn"
            data-variant="primary"
            onClick={() => destructiveDlg()?.close()}
          >
            永久削除
          </button>
        </footer>
      </dialog>

      <DocSection title="Code">
        <pre class="docs-code">
          <code>{CODE}</code>
        </pre>
      </DocSection>
    </ComponentDoc>
  )
}

function DialogLivePreview() {
  const [size, setSize] = createSignal<DialogSize>('m')
  const [variant, setVariant] = createSignal<DialogVariant>('default')
  const [title, setTitle] = createSignal('削除の確認')
  const [body, setBody] = createSignal('この項目を削除します。この操作は取り消せません。')

  const binders = [
    bind({
      target: signalTarget('dialog.size', size, (v) => setSize(v as DialogSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'dialog', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('dialog.variant', variant, (v) => setVariant(v as DialogVariant)),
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
      <dialog
        ref={selectable}
        class="creo-dialog"
        data-size={size()}
        data-variant={variant() === 'default' ? undefined : variant()}
        open
        style={{ position: 'static', margin: 0 }}
      >
        <header class="creo-dialog-header">
          <h2 class="creo-dialog-title">{title()}</h2>
        </header>
        <div class="creo-dialog-body">
          <p>{body()}</p>
        </div>
        <footer class="creo-dialog-footer">
          <button type="button" class="creo-btn" data-variant="secondary">
            キャンセル
          </button>
          <button type="button" class="creo-btn" data-variant="primary">
            {variant() === 'destructive' ? '永久削除' : 'OK'}
          </button>
        </footer>
      </dialog>
    </EditorPlayground>
  )
}
