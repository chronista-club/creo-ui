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
    attr: 'checked',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 controlled / uncontrolled どちらも可',
  },
  {
    attr: 'disabled',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 opacity 0.5 + cursor not-allowed',
  },
  {
    attr: 'indeterminate',
    values: '(JS only、 element.indeterminate = true)',
    def: '—',
    meaning: '部分選択を表す native state、 mixed checked group の親に',
  },
] as const

const TOKENS = [
  { slot: 'accent (checked color)', token: 'color.brand.primary' },
  { slot: 'label color', token: 'color.text.primary' },
  { slot: 'gap (input + label)', token: 'layout.gap.tight' },
  { slot: 'font-size', token: 'typography.size.m' },
  { slot: 'focus ring', token: 'color.brand.primary (2px outline + 2px offset)' },
] as const

const CODE = `<!-- 基本 -->
<label class="creo-checkbox">
  <input type="checkbox" class="creo-checkbox-input" />
  <span>規約に同意します</span>
</label>

<!-- Checked, disabled -->
<label class="creo-checkbox">
  <input type="checkbox" class="creo-checkbox-input" checked disabled />
  <span>処理中</span>
</label>

<!-- Indeterminate (JS で set) -->
<label class="creo-checkbox">
  <input type="checkbox" class="creo-checkbox-input" ref={el => el && (el.indeterminate = true)} />
  <span>一部選択</span>
</label>`

export default function Checkbox() {
  return (
    <ComponentDoc
      title="Checkbox"
      lead={
        <>
          複数選択可能な binary state の form input です。native の{' '}
          <code>&lt;input type="checkbox"&gt;</code> を <code>accent-color</code> で brand
          カラーに染める最小実装で、keyboard / a11y は browser 標準に任せます。indeterminate は JS
          から element に直接設定します。
        </>
      }
      playgroundHint="playground checkbox の checked / disabled / label を即時編集できます。"
      preview={
        <>
          <CheckboxLivePreview />
          <PreviewGroup label="States">
            <label class="creo-checkbox">
              <input type="checkbox" class="creo-checkbox-input" />
              <span>Unchecked</span>
            </label>
            <label class="creo-checkbox">
              <input type="checkbox" class="creo-checkbox-input" checked />
              <span>Checked</span>
            </label>
            <label class="creo-checkbox">
              <input type="checkbox" class="creo-checkbox-input" disabled />
              <span>Disabled</span>
            </label>
            <label class="creo-checkbox">
              <input type="checkbox" class="creo-checkbox-input" disabled checked />
              <span>Disabled checked</span>
            </label>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          <code>&lt;label&gt;</code> で input を囲み、click 範囲を label 全体に広げます。
        </>,
        'keyboard: Tab で focus し、Space で toggle します（native 挙動）。',
        <>
          <code>:focus-visible</code> で 2px の outline を表示します（pointer click
          では表示しません）。
        </>,
        <>
          disabled には <code>disabled</code> 属性を使用します（aria-disabled より真の disabled
          を優先します）。
        </>,
        'indeterminate は視覚的な合図のみで、keyboard 操作を行うと通常の toggle に戻ります（native 挙動）。',
      ]}
      code={CODE}
    />
  )
}

function CheckboxLivePreview() {
  const [checked, setChecked] = createSignal(false)
  const [disabled, setDisabled] = createSignal(false)
  const [label, setLabel] = createSignal('規約に同意します')

  const binders = [
    bind({
      target: signalTarget('checkbox.checked', checked, setChecked),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'checkbox', label: 'Checked', order: 1 },
    }),
    bind({
      target: signalTarget('checkbox.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'checkbox', label: 'Disabled', order: 2 },
    }),
    bind({
      target: signalTarget('checkbox.label', label, setLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'checkbox-live-preview' })

  return (
    <EditorPlayground>
      <label ref={selectable} class="creo-checkbox">
        <input
          type="checkbox"
          class="creo-checkbox-input"
          checked={checked()}
          disabled={disabled()}
        />
        <span>{label()}</span>
      </label>
    </EditorPlayground>
  )
}
