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
    attr: 'data-placement',
    values: 'right (default) / left / top / bottom',
    def: 'right',
    meaning: 'drawer の出現方向、 desktop = side、 mobile = bottom が慣習',
  },
  {
    attr: 'data-size',
    values: 's / m / l / xl',
    def: 'm',
    meaning: 'drawer 寸法 (320 / 480 / 640 / 800 px)',
  },
] as const

const TOKENS = [
  { slot: 'backdrop', token: 'rgba(0,0,0,0.5) (::backdrop)' },
  { slot: 'background', token: 'color.surface.surface' },
  { slot: 'border', token: 'color.surface.border 1px (反対側)' },
  { slot: 'shadow', token: 'shadow.l' },
  { slot: 'header padding', token: 'spacing.s × spacing.m' },
  { slot: 'body padding', token: 'spacing.m' },
  { slot: 'animation', token: 'transform translate ± duration.normal' },
] as const

const CODE = `<button type="button" class="creo-btn" onclick="rightDrawer.showModal()">
  Open
</button>

<dialog class="creo-drawer" data-placement="right" data-size="m" id="rightDrawer">
  <header class="creo-drawer-header">
    <h2 class="creo-drawer-title">Settings</h2>
    <button type="button" class="creo-btn" data-variant="ghost"
            aria-label="閉じる" onclick="this.closest('dialog').close()">
      ✕
    </button>
  </header>
  <div class="creo-drawer-body">
    ...
  </div>
  <footer class="creo-drawer-footer">
    ...
  </footer>
</dialog>

<!-- Bottom drawer (mobile-friendly) -->
<dialog class="creo-drawer" data-placement="bottom" data-size="l">
  ...
</dialog>`

type DrawerPlacement = 'right' | 'left' | 'top' | 'bottom'
type DrawerSize = 's' | 'm' | 'l' | 'xl'

export default function Drawer() {
  const [rightDrawer, setRightDrawer] = createSignal<HTMLDialogElement | null>(null)
  const [bottomDrawer, setBottomDrawer] = createSignal<HTMLDialogElement | null>(null)

  const openRight: JSX.EventHandler<HTMLButtonElement, MouseEvent> = () => {
    rightDrawer()?.showModal()
  }
  const openBottom: JSX.EventHandler<HTMLButtonElement, MouseEvent> = () => {
    bottomDrawer()?.showModal()
  }

  return (
    <ComponentDoc
      title="Drawer"
      lead={
        <>
          画面端からスライドインするパネルです。sidebar の拡張、detail view、mobile menu、form
          editor などに使います。native の <code>&lt;dialog&gt;</code> + <code>showModal()</code> で
          focus trap・backdrop・Esc を browser に任せつつ、Drawer 固有の 4 方向 placement と
          animation を CSS で実装しています。
        </>
      }
      playgroundHint={
        <>
          playground drawer の placement / size / title / body を即時編集できます（inline{' '}
          <code>&lt;dialog open&gt;</code> 表示 — 真の modal は下の Open ボタンから試せます）。
        </>
      }
      preview={
        <>
          <DrawerLivePreview />
          <PreviewGroup label="Open drawer (modal)">
            <button type="button" class="creo-btn" data-variant="primary" onClick={openRight}>
              Right drawer
            </button>
            <button type="button" class="creo-btn" data-variant="secondary" onClick={openBottom}>
              Bottom drawer
            </button>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="Drawer vs Dialog vs Popover">
          <ul class="docs-bullet-list">
            <li>
              <strong>Drawer</strong> — slide-in する side panel で、情報量の多い content / form /
              settings を扱う modal です。
            </li>
            <li>
              <strong>Dialog</strong> — 画面中央の modal
              で、削除確認など短い決定を求めるときに使います。
            </li>
            <li>
              <strong>Popover</strong> — non-modal で、inline の補足や preview
              を表示するときに使います。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          native の <code>&lt;dialog&gt;</code> + <code>showModal()</code> により、focus trap / Esc
          / <code>role="dialog"</code> + <code>aria-modal="true"</code> が自動で機能します。
        </>,
        <>
          title には <code>aria-labelledby</code>、body の説明には <code>aria-describedby</code>{' '}
          を指定します。
        </>,
        <>
          icon-only の close button には <code>aria-label="閉じる"</code> の指定が必須です。
        </>,
        'mobile では親指で操作しやすい bottom placement が推奨です（OS の sheet 慣習に準拠）。',
        '長い form を含む場合は Cancel + Save を footer に固定（sticky）し、scroll で隠れないようにします。',
      ]}
      code={CODE}
    >
      <dialog
        class="creo-drawer"
        data-placement="right"
        data-size="m"
        ref={setRightDrawer}
        aria-labelledby="drawer-right-title"
        aria-describedby="drawer-right-body"
      >
        <header class="creo-drawer-header">
          <h2 class="creo-drawer-title" id="drawer-right-title">
            Settings
          </h2>
          <button
            type="button"
            class="creo-btn"
            data-variant="ghost"
            data-size="s"
            aria-label="閉じる"
            onClick={() => rightDrawer()?.close()}
          >
            ✕
          </button>
        </header>
        <div class="creo-drawer-body" id="drawer-right-body">
          <p>Right drawer（default placement、size md = 480px）です。</p>
          <p>backdrop / Esc / focus trap は browser native で動作します。</p>
        </div>
        <footer class="creo-drawer-footer">
          <button
            type="button"
            class="creo-btn"
            data-variant="secondary"
            onClick={() => rightDrawer()?.close()}
          >
            Cancel
          </button>
          <button
            type="button"
            class="creo-btn"
            data-variant="primary"
            onClick={() => rightDrawer()?.close()}
          >
            Save
          </button>
        </footer>
      </dialog>

      <dialog
        class="creo-drawer"
        data-placement="bottom"
        data-size="l"
        ref={setBottomDrawer}
        aria-labelledby="drawer-bottom-title"
      >
        <header class="creo-drawer-header">
          <h2 class="creo-drawer-title" id="drawer-bottom-title">
            Mobile menu
          </h2>
          <button
            type="button"
            class="creo-btn"
            data-variant="ghost"
            data-size="s"
            aria-label="閉じる"
            onClick={() => bottomDrawer()?.close()}
          >
            ✕
          </button>
        </header>
        <div class="creo-drawer-body">
          <p>Bottom drawer（mobile-friendly な placement、size lg = 640px の縦方向サイズ）です。</p>
          <p>
            親指で押しやすい tap area と sheet 形式は iOS / Android の標準的な慣習に沿っています。
          </p>
        </div>
      </dialog>
    </ComponentDoc>
  )
}

function DrawerLivePreview() {
  const [placement, setPlacement] = createSignal<DrawerPlacement>('right')
  const [size, setSize] = createSignal<DrawerSize>('m')
  const [title, setTitle] = createSignal('Settings')
  const [body, setBody] = createSignal(
    'placement / size を inspector panel から切り替えると、border の位置と entrance animation が追従します。',
  )

  const binders = [
    bind({
      target: signalTarget('drawer.placement', placement, (v) =>
        setPlacement(v as DrawerPlacement),
      ),
      control: select(['right', 'left', 'top', 'bottom'] as const),
      placement: { semantic: 'tool', group: 'drawer', label: 'Placement', order: 1 },
    }),
    bind({
      target: signalTarget('drawer.size', size, (v) => setSize(v as DrawerSize)),
      control: select(['s', 'm', 'l', 'xl'] as const),
      placement: { semantic: 'tool', group: 'drawer', label: 'Size', order: 2 },
    }),
    bind({
      target: signalTarget('drawer.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('drawer.body', body, setBody),
      control: string('textarea'),
      placement: { semantic: 'tool', group: 'content', label: 'Body', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'drawer-live-preview' })
  const vertical = () => placement() === 'top' || placement() === 'bottom'

  return (
    <EditorPlayground>
      <dialog
        ref={selectable}
        class="creo-drawer"
        data-placement={placement()}
        data-size={size()}
        open
        style={{
          position: 'static',
          margin: '0',
          'max-width': '100%',
          width: vertical() ? '100%' : undefined,
          height: '240px',
        }}
      >
        <header class="creo-drawer-header">
          <h2 class="creo-drawer-title">{title()}</h2>
        </header>
        <div class="creo-drawer-body">
          <p>{body()}</p>
        </div>
        <footer class="creo-drawer-footer">
          <button type="button" class="creo-btn" data-variant="secondary">
            Cancel
          </button>
          <button type="button" class="creo-btn" data-variant="primary">
            Save
          </button>
        </footer>
      </dialog>
    </EditorPlayground>
  )
}
