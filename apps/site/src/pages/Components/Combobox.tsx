import {
  bind,
  boolean,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'list (on <input>)',
    values: '(datalist id)',
    def: '—',
    meaning: 'native HTML、 input と <datalist> を関連付け、 option suggestion を起動',
  },
  {
    attr: '<datalist id>',
    values: '(string)',
    def: '—',
    meaning: '対応 <input list> から参照される option container',
  },
  {
    attr: '<option value>',
    values: '(string)',
    def: '—',
    meaning: 'suggestion 候補、 textContent で 表示 label',
  },
] as const

const TOKENS = [
  { slot: '(consumes input tokens)', token: 'creo-input style 全部' },
  { slot: 'datalist suggestion bg', token: 'browser default (UA stylesheet)' },
  { slot: 'datalist option text', token: 'color.text.primary' },
  { slot: 'border (focus)', token: 'color.brand.primary 2px (input と同 token)' },
] as const

const CODE = `<label for="country">Country</label>
<input class="creo-input" id="country" type="text" list="countries"
       placeholder="Type to search…" />

<datalist id="countries">
  <option value="Japan"></option>
  <option value="United States"></option>
  <option value="Germany"></option>
  <option value="France"></option>
  ...
</datalist>

<!-- With form-field wrapper + helper text -->
<div class="creo-form-field">
  <label class="creo-form-field-label" for="lang">Language</label>
  <input class="creo-input" id="lang" list="langs" />
  <datalist id="langs">
    <option value="TypeScript"></option>
    <option value="Rust"></option>
    <option value="Swift"></option>
  </datalist>
  <p class="creo-helper-text">type-ahead で suggestion、 free text も可</p>
</div>`

type InputVariant = 'bordered' | 'filled'
type InputSize = 's' | 'm' | 'l'

export default function Combobox() {
  return (
    <ComponentDoc
      title="Combobox"
      lead={
        <>
          input と suggestion list を組み合わせ、type-ahead で候補を絞り込む UI です。native HTML の{' '}
          <code>&lt;input list="..."&gt;</code> + <code>&lt;datalist&gt;</code> で実装しており、
          keyboard / a11y / 開閉制御は browser が自動で行う JS-zero 構成です。自前の dropdown
          より軽量で、OS の UA stylesheet を尊重するため Apple HIG / GNOME / Windows の native
          挙動に準拠します。
        </>
      }
      playgroundHint="playground combobox の variant / size / disabled / label / placeholder を即時編集できます。"
      preview={
        <>
          <ComboboxLivePreview />
          <div class="docs-preview-row-label">Country picker</div>
          <div class="creo-form-field">
            <label class="creo-form-field-label" for="country">
              Country
            </label>
            <input
              class="creo-input"
              id="country"
              type="text"
              list="country-list"
              placeholder="Type to search…"
            />
            <datalist id="country-list">
              <option value="Japan" />
              <option value="United States" />
              <option value="United Kingdom" />
              <option value="Germany" />
              <option value="France" />
              <option value="Brazil" />
              <option value="India" />
              <option value="Korea" />
              <option value="China" />
              <option value="Italy" />
            </datalist>
            <p class="creo-helper-text">
              入力すると suggestion が表示されます。free text
              入力も可能です（国名以外も入力できます）。
            </p>
          </div>

          <div class="docs-preview-row-label">Browser shortcut (filled variant + s)</div>
          <div class="creo-form-field">
            <label class="creo-form-field-label" for="cmd">
              Command
            </label>
            <input
              class="creo-input"
              id="cmd"
              data-variant="filled"
              data-size="s"
              type="text"
              list="cmd-list"
              placeholder=":save / :run / :build…"
            />
            <datalist id="cmd-list">
              <option value=":save" />
              <option value=":run" />
              <option value=":build" />
              <option value=":test" />
              <option value=":publish" />
              <option value=":deploy" />
            </datalist>
          </div>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Combobox vs Select vs Menu">
          <ul class="docs-bullet-list">
            <li>
              <strong>Combobox</strong> — input + suggestion の構成で、free text 入力と type-ahead
              検索が可能です。
            </li>
            <li>
              <strong>Select</strong> — 固定の option から 1 つ選択します。free text
              入力はできません（将来 native &lt;select&gt; wrap で対応予定です）。
            </li>
            <li>
              <strong>Menu</strong> — action 群を並べて click で実行する UI であり、input
              ではありません。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          native の <code>&lt;input list&gt;</code> + <code>&lt;datalist&gt;</code> により、
          keyboard / 矢印キー / Enter 操作は全 browser で自動対応します。
        </>,
        <>
          <code>&lt;label for&gt;</code> と <code>id</code> で input を関連付けます（form-field
          と同じ a11y ルールです）。
        </>,
        'UA stylesheet により OS native の dropdown が表示されます（Mac = Native pop、Win = list 等）。',
        'option 数は 100 件以下が実用的です。大規模な候補には server-side filter + custom UI を検討してください。',
        'datalist は browser 制御のため視覚的なカスタマイズができません。styling が必要な場合は別 component を検討してください。',
      ]}
      code={CODE}
    />
  )
}

function ComboboxLivePreview() {
  const [variant, setVariant] = createSignal<InputVariant>('bordered')
  const [size, setSize] = createSignal<InputSize>('m')
  const [disabled, setDisabled] = createSignal(false)
  const [label, setLabel] = createSignal('Language')
  const [placeholder, setPlaceholder] = createSignal('Type to search…')

  const binders = [
    bind({
      target: signalTarget('combobox.variant', variant, (v) => setVariant(v as InputVariant)),
      control: select(['bordered', 'filled'] as const),
      placement: { semantic: 'tool', group: 'combobox', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('combobox.size', size, (v) => setSize(v as InputSize)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'combobox', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('combobox.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'combobox', label: 'Disabled', order: 3 },
    }),
    bind({
      target: signalTarget('combobox.label', label, setLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Field label', order: 1 },
    }),
    bind({
      target: signalTarget('combobox.placeholder', placeholder, setPlaceholder),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Placeholder', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'combobox-live-preview' })

  return (
    <EditorPlayground>
      <div class="creo-form-field" style={{ width: '100%', 'max-width': '360px' }}>
        <label class="creo-form-field-label" for="combobox-playground">
          {label()}
        </label>
        <input
          ref={selectable}
          class="creo-input"
          id="combobox-playground"
          type="text"
          list="combobox-playground-list"
          data-variant={variant() === 'filled' ? 'filled' : undefined}
          data-size={size()}
          disabled={disabled()}
          placeholder={placeholder()}
        />
        <datalist id="combobox-playground-list">
          <option value="TypeScript" />
          <option value="Rust" />
          <option value="Swift" />
          <option value="SolidJS" />
          <option value="OKLCH" />
          <option value="Style Dictionary" />
        </datalist>
      </div>
    </EditorPlayground>
  )
}
