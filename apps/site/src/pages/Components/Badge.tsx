import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'neutral / brand / success / warning / error / info',
    def: 'neutral',
    meaning: '色 hint、 semantic 系は color.semantic.* を使った tint',
  },
] as const

const TOKENS = [
  { slot: 'background (neutral)', token: 'color.surface.bg-subtle' },
  { slot: 'background (brand)', token: 'color.brand.primary-subtle' },
  {
    slot: 'background (semantic)',
    token: 'color.semantic.{success/warning/error/info} (20% tint)',
  },
  { slot: 'text color', token: 'color.text.secondary / brand / semantic.*' },
  { slot: 'padding', token: '2px × spacing.s' },
  { slot: 'font-size', token: 'typography.size.s' },
  { slot: 'font-weight', token: 'typography.weight.medium' },
  { slot: 'border-radius', token: 'radius.full (pill)' },
] as const

const CODE = `<span class="creo-badge">Neutral</span>
<span class="creo-badge" data-variant="brand">v0.14.0</span>
<span class="creo-badge" data-variant="success">42</span>
<span class="creo-badge" data-variant="warning">Beta</span>
<span class="creo-badge" data-variant="error">Critical</span>
<span class="creo-badge" data-variant="info">New</span>`

type BadgeVariant = 'neutral' | 'brand' | 'success' | 'warning' | 'error' | 'info'

export default function Badge() {
  return (
    <ComponentDoc
      title="Badge"
      lead="pill 型のステータス・カウント・タグ表示です。unread count / online status / version number / tag list などの inline 強調に使います。6 種類の variant（neutral + 5 semantic）を備え、fully rounded（radius.full）で keyboard 操作は不要です。"
      playgroundHint={
        <>
          playground badge の variant (6 種) / text を即時編集できます（padding は{' '}
          <code>--_badge-*</code> を自動発見）。
        </>
      }
      preview={
        <>
          <BadgeLivePreview />
          <PreviewGroup label="Variants">
            <span class="creo-badge">Neutral</span>
            <span class="creo-badge" data-variant="brand">
              Brand
            </span>
            <span class="creo-badge" data-variant="success">
              Success
            </span>
            <span class="creo-badge" data-variant="warning">
              Warning
            </span>
            <span class="creo-badge" data-variant="error">
              Error
            </span>
            <span class="creo-badge" data-variant="info">
              Info
            </span>
          </PreviewGroup>
          <PreviewGroup label="Use cases">
            <span class="creo-badge" data-variant="brand">
              v0.14.0
            </span>
            <span class="creo-badge" data-variant="success">
              42
            </span>
            <span class="creo-badge" data-variant="warning">
              Beta
            </span>
            <span class="creo-badge">design-system</span>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          数字のみの badge（例: unread count）には <code>aria-label="3 件未読"</code>{' '}
          のような説明を持たせます。
        </>,
        <>
          装飾のみの badge は <code>aria-hidden="true"</code> にしても問題ありません。
        </>,
        '色だけで意味を伝えず、icon や text（例: "Beta" などの文字）を併用します。',
        'interactive ではないため keyboard focus は不要です（button にする場合は別 component を使います）。',
      ]}
      doList={[
        '短い text（1〜3 語、数字、1 行）に留めます。',
        'inline で大きさを揃えます（font-size: sm 固定）。',
        'semantic variant は意味通りに使います（success = positive、error = blocking）。',
      ]}
      dontList={[
        '長い文を入れないでください（overflow や visual noise の原因になります）。',
        'interactive にしないでください（badge は status、button は action です）。',
        '6 variant を超える色を増やさないでください（semantic 系 5 種 + neutral で十分です）。',
      ]}
      code={CODE}
    />
  )
}

function BadgeLivePreview() {
  const [variant, setVariant] = createSignal<BadgeVariant>('brand')
  const [text, setText] = createSignal('v0.14.0')

  const binders = [
    bind({
      target: signalTarget('badge.variant', variant, (v) => setVariant(v as BadgeVariant)),
      control: select(['neutral', 'brand', 'success', 'warning', 'error', 'info'] as const),
      placement: { semantic: 'tool', group: 'badge', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('badge.text', text, setText),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Text', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'badge-live-preview' })

  return (
    <EditorPlayground>
      <span
        ref={selectable}
        class="creo-badge"
        data-variant={variant() === 'neutral' ? undefined : variant()}
      >
        {text()}
      </span>
    </EditorPlayground>
  )
}
