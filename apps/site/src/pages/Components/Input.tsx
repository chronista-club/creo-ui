import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'type',
    values: 'text / email / password / number / search / url / tel',
    def: 'text',
    meaning: 'native HTML input type',
  },
  {
    attr: 'data-variant',
    values: 'bordered / filled',
    def: 'bordered',
    meaning: '視覚的 emphasis',
  },
  { attr: 'data-size', values: 's / m / l', def: 'm', meaning: '5 tier convention 中央' },
  {
    attr: 'data-state',
    values: 'default / error',
    def: 'default',
    meaning: 'validation state (aria-invalid と連動)',
  },
  {
    attr: 'disabled / readonly / required',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML 属性',
  },
] as const

const TOKENS = [
  { slot: 'background (bordered)', token: 'color.surface.surface' },
  { slot: 'background (filled)', token: 'color.surface.bg-subtle' },
  { slot: 'border (default)', token: 'color.surface.border 1px' },
  { slot: 'border (focus)', token: 'color.brand.primary 2px' },
  { slot: 'border (error)', token: 'color.semantic.error 1.5px' },
  { slot: 'text', token: 'color.text.primary' },
  { slot: 'placeholder', token: 'color.text.tertiary' },
  { slot: 'padding', token: 'spacing.s × spacing.m' },
  { slot: 'border-radius', token: 'radius.{xs/s/m}' },
  { slot: 'min-height', token: 'layout.target.{focus/tap}' },
] as const

const CODE = `<!-- Basic bordered -->
<label for="email">Email</label>
<input id="email" class="creo-input" type="email" placeholder="you@example.com">

<!-- Filled, large -->
<input class="creo-input" type="text" data-variant="filled" data-size="l">

<!-- Error state -->
<input
  class="creo-input"
  type="text"
  data-state="error"
  aria-invalid="true"
  aria-describedby="pw-err"
>
<p id="pw-err" class="creo-helper-text creo-helper-text--error">パスワードが短すぎます</p>`

type InputVariant = 'bordered' | 'filled'
type InputSize = 's' | 'm' | 'l'

export default function Input() {
  return (
    <ComponentDoc
      title="Input"
      lead={
        <>
          single-line text field (native <code>&lt;input&gt;</code>)。 form の主役。 Creo aesthetic
          では "輪郭の柔らかさ + focus 時のはっきりした意思" を両立。
        </>
      }
      playgroundHint="playground input の variant / size / placeholder / value / disabled を即時編集できる。"
      preview={
        <>
          <InputLivePreview />
          <PreviewGroup label="Variants × Sizes" class="cu-col cu-gap-s docs-preview-stack">
            <input class="creo-input" type="text" placeholder="Bordered s" data-size="s" />
            <input class="creo-input" type="text" placeholder="Bordered m (default)" />
            <input class="creo-input" type="text" placeholder="Bordered l" data-size="l" />
            <input class="creo-input" type="text" placeholder="Filled m" data-variant="filled" />
          </PreviewGroup>
          <PreviewGroup label="States" class="cu-col cu-gap-s docs-preview-stack">
            <input
              class="creo-input"
              type="text"
              data-state="error"
              aria-invalid="true"
              placeholder="Error state"
            />
            <input class="creo-input" type="text" disabled value="Disabled" />
            <input class="creo-input" type="text" readonly value="Read only" />
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          必ず <code>&lt;label for="id"&gt;</code> を関連付ける (implicit / explicit どちらでも)
        </>,
        <>
          error state は <code>aria-invalid="true"</code> + <code>aria-describedby</code>{' '}
          でメッセージを関連付け
        </>,
        'placeholder を label 代わりに使わない (focus 時に消えて context が失われる)',
        <>
          autocomplete 属性を適切に (<code>email</code> / <code>current-password</code> 等)
        </>,
        'error は色だけで示さない (色覚多様性配慮、 aria-invalid + icon 併用)',
      ]}
    >
      <DocSection title="Code">
        <pre class="docs-code">
          <code>{CODE}</code>
        </pre>
        <p class="docs-page-helper">
          詳細 spec:{' '}
          <a
            href="https://github.com/chronista-club/creo-ui/blob/main/docs/components/input.md"
            target="_blank"
            rel="noopener noreferrer"
          >
            docs/components/input.md ↗
          </a>
        </p>
      </DocSection>
    </ComponentDoc>
  )
}

function InputLivePreview() {
  const [variant, setVariant] = createSignal<InputVariant>('bordered')
  const [size, setSize] = createSignal<InputSize>('m')
  const [placeholder, setPlaceholder] = createSignal('you@example.com')
  const [value, setValue] = createSignal('')
  const [disabled, setDisabled] = createSignal(false)

  const binders = [
    bind({
      target: signalTarget('input.variant', variant, (v) => setVariant(v as InputVariant)),
      control: select(['bordered', 'filled'] as const),
      placement: { semantic: 'tool', group: 'input', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('input.size', size, (v) => setSize(v as InputSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'input', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('input.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'input', label: 'Disabled', order: 3 },
    }),
    bind({
      target: signalTarget('input.placeholder', placeholder, setPlaceholder),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Placeholder', order: 1 },
    }),
    bind({
      target: signalTarget('input.value', value, setValue),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Value', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'input-live-preview' })

  return (
    <EditorPlayground>
      <input
        ref={selectable}
        class="creo-input"
        type="text"
        data-variant={variant() === 'bordered' ? undefined : variant()}
        data-size={size()}
        placeholder={placeholder()}
        value={value()}
        disabled={disabled()}
        onInput={(e) => setValue(e.currentTarget.value)}
      />
    </EditorPlayground>
  )
}
