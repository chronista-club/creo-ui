import {
  bind,
  boolean,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal, Show } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground, PreviewGroup } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'popover',
    values: '(boolean attribute)',
    def: '—',
    meaning: 'native HTML Popover API、 browser 自動で focus / outside-click / Esc 処理',
  },
  {
    attr: 'popovertarget',
    values: '(menu id)',
    def: '—',
    meaning: 'trigger button 側、 開閉対象 menu の id を指定',
  },
  {
    attr: 'data-variant (on .creo-menu-item)',
    values: 'destructive',
    def: '—',
    meaning: '危険な action (削除等) は error 色 hint',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface + shadow.l' },
  { slot: 'border', token: 'color.surface.border 1px' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'item padding', token: 'spacing.xs × spacing.s' },
  { slot: 'item hover bg', token: 'color.surface.bg-subtle' },
  { slot: 'item destructive', token: 'color.semantic.error' },
  { slot: 'separator', token: 'color.surface.border 1px' },
  { slot: 'min-width', token: '180px (適切な readability)' },
] as const

const CODE = `<button type="button" class="creo-btn" popovertarget="menu1">
  ⋯ Actions
</button>

<div class="creo-menu" id="menu1" popover>
  <div class="creo-menu-label">Edit</div>
  <button type="button" class="creo-menu-item">Rename</button>
  <button type="button" class="creo-menu-item">Duplicate</button>
  <hr class="creo-menu-separator" />
  <button type="button" class="creo-menu-item" data-variant="destructive">
    Delete
  </button>
</div>`

export default function Menu() {
  return (
    <ComponentDoc
      title="Menu (Dropdown)"
      lead={
        <>
          context-specific action を集約する dropdown menu です。native HTML Popover API (Chrome
          114+ / Safari 17+ / Firefox 125+) を base に、focus trap / outside-click / Esc close を{' '}
          <strong>browser に任せる</strong> JS-light 実装です。trigger button + popover container +
          items の 3 part で構成されます。
        </>
      }
      playgroundHint="playground menu の section label / separator / destructive item / item label を即時編集できます。"
      preview={
        <>
          <MenuLivePreview />
          <PreviewGroup label="Basic menu">
            <button type="button" class="creo-btn" data-variant="ghost" popovertarget="menu-basic">
              ⋯ Actions
            </button>
            <div class="creo-menu" id="menu-basic" popover>
              <div class="creo-menu-label">Edit</div>
              <button type="button" class="creo-menu-item">
                Rename
              </button>
              <button type="button" class="creo-menu-item">
                Duplicate
              </button>
              <button type="button" class="creo-menu-item">
                Move to…
              </button>
              <hr class="creo-menu-separator" />
              <div class="creo-menu-label">Danger</div>
              <button type="button" class="creo-menu-item" data-variant="destructive">
                Delete
              </button>
            </div>
          </PreviewGroup>
          <p class="docs-page-helper">
            ↑ button を click すると popover として open します。Esc / 外 click で close します
            (browser native)。
          </p>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Menu vs Popover vs Dialog">
          <ul class="docs-bullet-list">
            <li>
              <strong>Menu</strong> — list of action items です。click で 1 つを選んで実行し、close
              します。
            </li>
            <li>
              <strong>Popover</strong> — small inline content です。form input や config 等の{' '}
              <strong>interactive UI</strong> を内包します。
            </li>
            <li>
              <strong>Dialog</strong> — modal で user 注意を hijack します。重要な決定 (削除確認等)
              に使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          native <code>popover</code> attribute により、browser 自動で focus 移動 / Esc close /
          outside-click close を行います。
        </>,
        <>
          trigger button に <code>popovertarget="{'<menu-id>'}"</code>、menu 側に <code>id</code> +{' '}
          <code>popover</code> 属性を指定します。
        </>,
        'arrow navigation は browser 標準では未提供のため、必要であれば別途 JS で実装します。',
        <>
          destructive item は <code>color.semantic.error</code> + 文字 hint を併用します (色 only
          NG)。
        </>,
        <>
          icon-only trigger には <code>aria-label</code> が必須です。
        </>,
      ]}
      code={CODE}
    />
  )
}

function MenuLivePreview() {
  const [showLabels, setShowLabels] = createSignal(true)
  const [separator, setSeparator] = createSignal(true)
  const [destructive, setDestructive] = createSignal(true)
  const [itemLabel, setItemLabel] = createSignal('Rename')

  const binders = [
    bind({
      target: signalTarget('menu.showLabels', showLabels, setShowLabels),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'menu', label: 'Section labels', order: 1 },
    }),
    bind({
      target: signalTarget('menu.separator', separator, setSeparator),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'menu', label: 'Separator', order: 2 },
    }),
    bind({
      target: signalTarget('menu.destructive', destructive, setDestructive),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'menu', label: 'Destructive item', order: 3 },
    }),
    bind({
      target: signalTarget('menu.itemLabel', itemLabel, setItemLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'First item label', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'menu-live-preview' })

  return (
    <EditorPlayground>
      <div class="creo-menu" style={{ position: 'static' }} ref={selectable}>
        <Show when={showLabels()}>
          <div class="creo-menu-label">Edit</div>
        </Show>
        <button type="button" class="creo-menu-item">
          {itemLabel()}
        </button>
        <button type="button" class="creo-menu-item">
          Duplicate
        </button>
        <button type="button" class="creo-menu-item">
          Move to…
        </button>
        <Show when={separator()}>
          <hr class="creo-menu-separator" />
        </Show>
        <Show when={destructive()}>
          <Show when={showLabels()}>
            <div class="creo-menu-label">Danger</div>
          </Show>
          <button type="button" class="creo-menu-item" data-variant="destructive">
            Delete
          </button>
        </Show>
      </div>
    </EditorPlayground>
  )
}
