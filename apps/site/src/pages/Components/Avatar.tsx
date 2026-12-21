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
    attr: 'data-size',
    values: 's / m / l / xl',
    def: 'm',
    meaning: 'diameter (24 / 32 / 44 / 64 px)',
  },
  { attr: 'data-shape', values: 'circle / square', def: 'circle', meaning: '形' },
] as const

const TOKENS = [
  { slot: 'diameter (s / m / l / xl)', token: '24 / 32 / 44 / 64 px (l = tap target)' },
  { slot: 'bg (initials fallback)', token: 'color.brand.primary-subtle' },
  { slot: 'color (initials)', token: 'color.text.primary' },
  { slot: 'font-size (initials)', token: 'typography.size.{xs/s/m/l} (size に応じて)' },
  { slot: 'border (square)', token: 'radius.s' },
  { slot: 'status dot', token: '25% of diameter, color.surface.surface 2px border' },
] as const

const CODE = `<!-- Image -->
<span class="creo-avatar">
  <img class="creo-avatar-image" src="/mako.jpg" alt="Mako" />
</span>

<!-- Initials fallback -->
<span class="creo-avatar">
  <span class="creo-avatar-initials" role="img" aria-label="Mako">M</span>
</span>

<!-- With status dot (online) -->
<span class="creo-avatar" data-size="l">
  <img class="creo-avatar-image" src="..." alt="User">
  <span class="creo-avatar-status" data-status="online" aria-hidden="true"></span>
</span>`

type AvatarSize = 's' | 'm' | 'l' | 'xl'
type AvatarShape = 'circle' | 'square'

const ROW_CLASS = 'cu-row cu-center cu-gap-m docs-preview-row docs-preview-row--baseline'

export default function Avatar() {
  return (
    <ComponentDoc
      title="Avatar"
      lead={
        <>
          User / account / project などの visual identity を
          <strong>小さな円形（または rounded square）</strong>
          に凝縮するコンポーネントです。list / header / comment thread で頻出し、image または
          initials fallback で表示します。
        </>
      }
      playgroundHint="playground avatar の size / shape / initials を即時編集できます。"
      preview={
        <>
          <AvatarLivePreview />
          <PreviewGroup label="Sizes (initials fallback)" class={ROW_CLASS}>
            <span class="creo-avatar" data-size="s">
              <span class="creo-avatar-initials" role="img" aria-label="Mako">
                M
              </span>
            </span>
            <span class="creo-avatar" data-size="m">
              <span class="creo-avatar-initials" role="img" aria-label="Claude">
                C
              </span>
            </span>
            <span class="creo-avatar" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Akira">
                A
              </span>
            </span>
            <span class="creo-avatar" data-size="xl">
              <span class="creo-avatar-initials" role="img" aria-label="Yui">
                Y
              </span>
            </span>
          </PreviewGroup>
          <PreviewGroup label="Shape × Size" class={ROW_CLASS}>
            <span class="creo-avatar" data-shape="circle" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Circle">
                ●
              </span>
            </span>
            <span class="creo-avatar" data-shape="square" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Square">
                ■
              </span>
            </span>
            <span class="creo-avatar" data-shape="square" data-size="xl">
              <span class="creo-avatar-initials" role="img" aria-label="Square XL">
                ■
              </span>
            </span>
          </PreviewGroup>
          <PreviewGroup label="With status dot" class={ROW_CLASS}>
            <span class="creo-avatar" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Online">
                O
              </span>
              <span class="creo-avatar-status" data-status="online" aria-hidden="true" />
            </span>
            <span class="creo-avatar" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Busy">
                B
              </span>
              <span class="creo-avatar-status" data-status="busy" aria-hidden="true" />
            </span>
            <span class="creo-avatar" data-size="l">
              <span class="creo-avatar-initials" role="img" aria-label="Offline">
                F
              </span>
              <span class="creo-avatar-status" data-status="offline" aria-hidden="true" />
            </span>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      accessibility={[
        <>
          <code>&lt;img&gt;</code> には必ず <code>alt</code> 属性を指定します。
        </>,
        <>
          initials fallback には <code>aria-label</code> で名前を明示します（"M"
          だけでは読み上げ時に判別できません）。
        </>,
        <>
          status dot は装飾のため <code>aria-hidden="true"</code> を付け、状態は別途 text
          で伝えます。
        </>,
      ]}
      code={CODE}
    />
  )
}

function AvatarLivePreview() {
  const [size, setSize] = createSignal<AvatarSize>('l')
  const [shape, setShape] = createSignal<AvatarShape>('circle')
  const [initials, setInitials] = createSignal('CU')

  const binders = [
    bind({
      target: signalTarget('avatar.size', size, (v) => setSize(v as AvatarSize)),
      control: select(['s', 'm', 'l', 'xl'] as const),
      placement: { semantic: 'tool', group: 'avatar', label: 'Size', order: 1 },
    }),
    bind({
      target: signalTarget('avatar.shape', shape, (v) => setShape(v as AvatarShape)),
      control: select(['circle', 'square'] as const),
      placement: { semantic: 'tool', group: 'avatar', label: 'Shape', order: 2 },
    }),
    bind({
      target: signalTarget('avatar.initials', initials, setInitials),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Initials', order: 1 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'avatar-live-preview' })

  return (
    <EditorPlayground>
      <span
        ref={selectable}
        class="creo-avatar"
        data-size={size()}
        data-shape={shape() === 'circle' ? undefined : shape()}
      >
        <span
          class="creo-avatar-initials"
          role="img"
          aria-label={`Avatar with initials ${initials()}`}
        >
          {initials()}
        </span>
      </span>
    </EditorPlayground>
  )
}
