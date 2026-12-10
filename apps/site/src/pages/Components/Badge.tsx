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
      lead="pill-shaped status / count / tag。unread count / online status / version number / tag list 等の inline 強調に。6 variant (neutral + 5 semantic)、fully rounded (radius.full)、keyboard 不要。"
      playgroundHint={
        <>
          playground badge の variant (6 種) / text を即時編集できる（padding は{' '}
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
          数字 only の badge (例: unread count) は <code>aria-label="3 件未読"</code>{' '}
          等の説明を持たせる
        </>,
        <>
          装飾 only の badge は <code>aria-hidden="true"</code> でも OK
        </>,
        'color だけで意味を伝えない (icon + text を併用、例: "Beta" 等の文字)',
        'interactive ではないので keyboard focus 不要 (button にする場合は別 component)',
      ]}
      doList={[
        '短い text (1-3 word、数字、1 行)',
        'inline で大きさを揃える (font-size: sm 固定)',
        'semantic variant を意味通り使う (success = positive、error = blocking)',
      ]}
      dontList={[
        '長い文を入れない (overflow + visual noise)',
        'interactive にしない (badge は status、button は action)',
        '6 variant を超える色を作らない (semantic 系 5 + neutral で十分)',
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
