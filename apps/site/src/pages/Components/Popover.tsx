import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, Show } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-size',
    values: 's / m / l',
    def: 'm',
    meaning: 'popover max-width (240 / 320 / 480 px)',
  },
  {
    attr: 'popover',
    values: '(boolean attribute)',
    def: '—',
    meaning: 'native HTML Popover API、 browser 自動で focus / Esc / outside-click 処理',
  },
  {
    attr: 'popovertarget (on trigger)',
    values: '(popover id)',
    def: '—',
    meaning: 'trigger button 側、 開閉対象 popover の id を指定',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface + shadow.l' },
  { slot: 'border', token: 'color.surface.border 1px' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'header padding', token: 'spacing.s × spacing.m' },
  { slot: 'body padding', token: 'spacing.m × spacing.m' },
  { slot: 'footer padding', token: 'spacing.s × spacing.m' },
  { slot: 'max-width (s/m/l)', token: '240 / 320 / 480 px' },
] as const

const CODE = `<button type="button" class="creo-btn" popovertarget="my-popover">
  Open
</button>

<div class="creo-popover" id="my-popover" popover>
  <div class="creo-popover-header">
    <h3 class="creo-popover-title">Title</h3>
  </div>
  <div class="creo-popover-body">
    <p>Content here.</p>
  </div>
  <div class="creo-popover-footer">
    <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
      Cancel
    </button>
    <button type="button" class="creo-btn" data-variant="primary" data-size="s">
      Confirm
    </button>
  </div>
</div>

<!-- Compact -->
<div class="creo-popover" id="tip" popover data-size="s">
  ...
</div>`

type PopoverSize = 's' | 'm' | 'l'

export default function Popover() {
  return (
    <ComponentDoc
      title="Popover"
      lead={
        <>
          inline interactive content panel — config / preview / form 等の "click で開く小さな UI"
          です。native HTML Popover API (Chrome 114+ / Safari 17+ / Firefox 125+) base で、focus
          trap / Esc / outside-click は browser が自動処理します。Tooltip と異なり{' '}
          <strong>interactive</strong> (内部 button / link / form OK) で、Dialog と異なり{' '}
          <strong>非 modal</strong> (background interaction を block しません)。
        </>
      }
      playgroundHint="playground popover の size / header / footer / title / body を即時編集できます。"
      preview={
        <>
          <PopoverLivePreview />
          <PreviewGroup label="Basic popover">
            <button type="button" class="creo-btn" data-variant="primary" popovertarget="pop-basic">
              Open popover
            </button>
            <div class="creo-popover" id="pop-basic" popover>
              <div class="creo-popover-header">
                <h3 class="creo-popover-title">Notification</h3>
              </div>
              <div class="creo-popover-body">
                <p>新しい version (v0.14.0) があります。 Update しますか？</p>
              </div>
              <div class="creo-popover-footer">
                <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
                  Later
                </button>
                <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                  Update
                </button>
              </div>
            </div>
          </PreviewGroup>

          <PreviewGroup label="Sizes (s / m / l)">
            <button type="button" class="creo-btn" data-variant="ghost" popovertarget="pop-s">
              s
            </button>
            <div class="creo-popover" id="pop-s" popover data-size="s">
              <div class="creo-popover-body">
                <p>Compact tip 表示。</p>
              </div>
            </div>
            <button type="button" class="creo-btn" data-variant="ghost" popovertarget="pop-l">
              l
            </button>
            <div class="creo-popover" id="pop-l" popover data-size="l">
              <div class="creo-popover-header">
                <h3 class="creo-popover-title">Large popover</h3>
              </div>
              <div class="creo-popover-body">
                <p>大きい content や form を含む popover。 max-width 480px。</p>
                <p>段落 2 行目。</p>
              </div>
            </div>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Popover vs Tooltip vs Dialog">
          <ul class="docs-bullet-list">
            <li>
              <strong>Popover</strong> — interactive (form / button) で non-modal、多行 OK です。
            </li>
            <li>
              <strong>Tooltip</strong> — 非 interactive で、hover/focus で出る短い text 補足です。
            </li>
            <li>
              <strong>Dialog</strong> — modal で background を block します。重要決定 (削除確認等)
              に使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          native <code>popover</code> attribute により、focus 移動 / Esc close / outside-click close
          が browser で自動処理されます。
        </>,
        <>
          trigger に <code>popovertarget</code>、popover 側に <code>id</code> + 属性を指定します。
        </>,
        <>
          title は <code>&lt;h3&gt;</code> 等の semantic heading で hierarchy を維持します。
        </>,
        'focus は trigger → popover 内へ自動移動し、close 時は trigger に戻ります。',
        '長 content (画面 60%+) の場合は drawer / dialog を検討してください。',
      ]}
      code={CODE}
    />
  )
}

function PopoverLivePreview() {
  const [size, setSize] = createSignal<PopoverSize>('m')
  const [header, setHeader] = createSignal(true)
  const [footer, setFooter] = createSignal(true)
  const [title, setTitle] = createSignal('Notification')
  const [body, setBody] = createSignal('新しい version (v0.14.0) があります。 Update しますか？')

  const binders = [
    bind({
      target: signalTarget('popover.size', size, (v) => setSize(v as PopoverSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'popover', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('popover.header', header, setHeader),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'popover', label: 'Header', order: 2 },
    }),
    bind({
      target: signalTarget('popover.footer', footer, setFooter),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'popover', label: 'Footer', order: 3 },
    }),
    bind({
      target: signalTarget('popover.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('popover.body', body, setBody),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Body text', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'popover-live-preview' })

  return (
    <EditorPlayground>
      <div class="creo-popover" data-size={size()} style={{ position: 'static' }} ref={selectable}>
        <Show when={header()}>
          <div class="creo-popover-header">
            <h3 class="creo-popover-title">{title()}</h3>
          </div>
        </Show>
        <div class="creo-popover-body">
          <p>{body()}</p>
        </div>
        <Show when={footer()}>
          <div class="creo-popover-footer">
            <button type="button" class="creo-btn" data-variant="secondary" data-size="s">
              Later
            </button>
            <button type="button" class="creo-btn" data-variant="primary" data-size="s">
              Update
            </button>
          </div>
        </Show>
      </div>
    </EditorPlayground>
  )
}
