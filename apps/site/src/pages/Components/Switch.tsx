import {
  bind,
  boolean,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'checked',
    values: '(boolean)',
    def: '—',
    meaning: 'native HTML、 ON / OFF の真の state',
  },
  {
    attr: 'disabled',
    values: '(boolean)',
    def: '—',
    meaning: 'opacity 低下 + cursor not-allowed',
  },
  {
    attr: 'role',
    values: '"switch" (推奨)',
    def: '—',
    meaning: 'screen reader に "ON / OFF" と読ませるための ARIA role',
  },
] as const

const TOKENS = [
  { slot: 'track (off)', token: 'color.surface.bg-subtle + border' },
  { slot: 'track (on)', token: 'color.brand.primary' },
  { slot: 'thumb', token: 'color.surface.bg-base + shadow.s' },
  { slot: 'transition', token: 'motion.duration.fast (160ms)' },
  { slot: 'gap (track + label)', token: 'layout.gap.tight' },
  { slot: 'focus ring', token: 'color.brand.primary (2px outline)' },
] as const

const CODE = `<label class="creo-switch">
  <input type="checkbox" class="creo-switch-input" role="switch" />
  <span class="creo-switch-track">
    <span class="creo-switch-thumb"></span>
  </span>
  <span>通知を受け取る</span>
</label>`

export default function Switch() {
  return (
    <ComponentDoc
      title="Switch"
      lead="即時反映の binary toggle です。設定の ON/OFF や feature flag の即時切替に使います (form submit 経由でなくその場で反映されます)。native checkbox を visually-hidden で残し、track / thumb は custom CSS で描画し、keyboard / a11y は native input が担保します。"
      playgroundHint="playground switch の checked / disabled / label を即時編集できます。"
      preview={
        <>
          <SwitchLivePreview />
          <PreviewGroup label="States">
            <label class="creo-switch">
              <input type="checkbox" class="creo-switch-input" role="switch" aria-checked="false" />
              <span class="creo-switch-track">
                <span class="creo-switch-thumb" />
              </span>
              <span>Off (default)</span>
            </label>
            <label class="creo-switch">
              <input
                type="checkbox"
                class="creo-switch-input"
                role="switch"
                checked
                aria-checked="true"
              />
              <span class="creo-switch-track">
                <span class="creo-switch-thumb" />
              </span>
              <span>On</span>
            </label>
            <label class="creo-switch">
              <input
                type="checkbox"
                class="creo-switch-input"
                role="switch"
                aria-checked="false"
                disabled
              />
              <span class="creo-switch-track">
                <span class="creo-switch-thumb" />
              </span>
              <span>Disabled off</span>
            </label>
            <label class="creo-switch">
              <input
                type="checkbox"
                class="creo-switch-input"
                role="switch"
                checked
                aria-checked="true"
                disabled
              />
              <span class="creo-switch-track">
                <span class="creo-switch-thumb" />
              </span>
              <span>Disabled on</span>
            </label>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Switch vs Checkbox">
          <ul class="docs-bullet-list">
            <li>
              <strong>Switch</strong> — 即時反映で、設定 / feature flag など ON/OFF
              単独で意味があります。
            </li>
            <li>
              <strong>Checkbox</strong> — form submit で反映され、複数選択 list / 規約同意など group
              の一部として使います。
            </li>
            <li>
              "設定 page で実装" なら switch、"form の中で複数選択" なら checkbox を使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          <code>role="switch"</code> が必須です (screen reader が "ON / OFF" と読み上げます)。
        </>,
        <>
          label 全体 click で toggle できるようにします (<code>&lt;label&gt;</code> wrapper)。
        </>,
        'keyboard: Tab で focus、Space / Enter で toggle します (native checkbox 挙動)。',
        'track はあくまで visual であり、真の state は隠れた input が保持します (keyboard で操作可能)。',
        <>
          <code>:focus-visible</code> で 2px outline ring (track 周り) を表示します。
        </>,
      ]}
      code={CODE}
    />
  )
}

function SwitchLivePreview() {
  const [checked, setChecked] = createSignal(false)
  const [disabled, setDisabled] = createSignal(false)
  const [label, setLabel] = createSignal('通知を受け取る')

  const binders = [
    bind({
      target: signalTarget('switch.checked', checked, setChecked),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'switch', label: 'Checked', order: 1 },
    }),
    bind({
      target: signalTarget('switch.disabled', disabled, setDisabled),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'switch', label: 'Disabled', order: 2 },
    }),
    bind({
      target: signalTarget('switch.label', label, setLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'switch-live-preview' })

  return (
    <EditorPlayground>
      <label ref={selectable} class="creo-switch">
        <input
          type="checkbox"
          class="creo-switch-input"
          role="switch"
          checked={checked()}
          disabled={disabled()}
          aria-checked={checked() ? 'true' : 'false'}
        />
        <span class="creo-switch-track">
          <span class="creo-switch-thumb" />
        </span>
        <span>{label()}</span>
      </label>
    </EditorPlayground>
  )
}
