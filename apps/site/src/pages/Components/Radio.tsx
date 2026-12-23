import {
  bind,
  boolean,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'name',
    values: '(string)',
    def: '—',
    meaning: '同 name の radio で 1 つのみ checked、 group を form する identifier',
  },
  {
    attr: 'value',
    values: '(string)',
    def: '—',
    meaning: 'submit 時の value、 form 内で必須',
  },
  {
    attr: 'checked',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 同 name group で初期 selected を指定',
  },
  {
    attr: 'disabled',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 opacity 0.5 + cursor not-allowed',
  },
] as const

const TOKENS = [
  { slot: 'accent (selected color)', token: 'color.brand.primary' },
  { slot: 'label color', token: 'color.text.primary' },
  { slot: 'gap (input + label)', token: 'layout.gap.tight' },
  { slot: 'font-size', token: 'typography.size.m' },
  { slot: 'focus ring', token: 'color.brand.primary (2px outline + 2px offset)' },
] as const

const CODE = `<fieldset>
  <legend>Theme</legend>

  <label class="creo-radio">
    <input type="radio" class="creo-radio-input" name="theme" value="light" />
    <span>Light</span>
  </label>

  <label class="creo-radio">
    <input type="radio" class="creo-radio-input" name="theme" value="dark" checked />
    <span>Dark</span>
  </label>

  <label class="creo-radio">
    <input type="radio" class="creo-radio-input" name="theme" value="auto" />
    <span>Auto</span>
  </label>
</fieldset>`

export default function Radio() {
  return (
    <ComponentDoc
      title="Radio"
      lead={
        <>
          排他選択 (同 group で 1 つのみ) の form input です。同 <code>name</code> 属性を持つ radio
          が group を成します。<code>accent-color</code> で brand 色に染めます。同等代替の{' '}
          <code>creo-segmented</code> も別途あります (toggle group の見た目)。
        </>
      }
      playgroundHint="playground radio の checked / disabled / label を即時編集できます（group 全体は scope が大きいため single radio で示しています）。"
      preview={
        <>
          <RadioLivePreview />
          <PreviewGroup label="Group (vertical)">
            <label class="creo-radio">
              <input type="radio" class="creo-radio-input" name="theme-demo" value="light" />
              <span>Light</span>
            </label>
            <label class="creo-radio">
              <input type="radio" class="creo-radio-input" name="theme-demo" value="dark" checked />
              <span>Dark (initial)</span>
            </label>
            <label class="creo-radio">
              <input type="radio" class="creo-radio-input" name="theme-demo" value="auto" />
              <span>Auto</span>
            </label>
          </PreviewGroup>
          <PreviewGroup label="Disabled">
            <label class="creo-radio">
              <input type="radio" class="creo-radio-input" name="d-demo" disabled />
              <span>Disabled</span>
            </label>
            <label class="creo-radio">
              <input type="radio" class="creo-radio-input" name="d-demo" disabled checked />
              <span>Disabled selected</span>
            </label>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          同 <code>name</code> で group 化し、keyboard arrow keys で同 group 内を移動できます
          (native)。
        </>,
        <>
          group 全体に <code>&lt;fieldset&gt;</code> + <code>&lt;legend&gt;</code>{' '}
          で見出しを付けることを推奨します。
        </>,
        'Tab は group 単位 (group に入る/出る) で移動し、group 内は arrow で navigate します (native)。',
        'Space で activate します (focus 中の radio が selected になります)。',
        '必ず 1 つは selected を default で持たせてください (none = unsubmitted form)。',
      ]}
      code={CODE}
    />
  )
}

function RadioLivePreview() {
  const [checked, setChecked] = createSignal(true)
  const [disabled, setDisabled] = createSignal(false)
  const [label, setLabel] = createSignal('Light')

  const binders = [
    bind({
      target: signalTarget('radio.checked', checked, setChecked),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'radio', label: 'Checked', order: 1 },
    }),
    bind({
      target: signalTarget('radio.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'radio', label: 'Disabled', order: 2 },
    }),
    bind({
      target: signalTarget('radio.label', label, setLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'radio-live-preview' })

  return (
    <EditorPlayground>
      <label ref={selectable} class="creo-radio">
        <input
          type="radio"
          class="creo-radio-input"
          name="radio-editor-demo"
          checked={checked()}
          disabled={disabled()}
        />
        <span>{label()}</span>
      </label>
    </EditorPlayground>
  )
}
