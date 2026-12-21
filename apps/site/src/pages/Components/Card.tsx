import {
  bind,
  boolean,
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
    values: 'default / elevated / outlined',
    def: 'default',
    meaning: '視覚的 lift / emphasis',
  },
  { attr: 'data-padding', values: 's / m / l', def: 'm', meaning: '内側余白の scale' },
  {
    attr: 'data-interactive',
    values: '"true"',
    def: '—',
    meaning: 'hover state を有効化 (button/link として使う場合)',
  },
] as const

const TOKENS = [
  { slot: 'background (default)', token: 'color.surface.surface' },
  { slot: 'background (elevated)', token: 'color.surface.surface + shadow.m' },
  { slot: 'background (outlined)', token: 'transparent + color.surface.border 1.5px' },
  { slot: 'padding', token: 'spacing.{s/m/l}' },
  { slot: 'border-radius', token: 'radius.m' },
  { slot: 'border (default)', token: 'color.surface.border 1px' },
  { slot: 'gap (title + body)', token: 'layout.gap.tight' },
] as const

const CODE = `<!-- Default -->
<article class="creo-card">
  <h3>Card title</h3>
  <p>説明文</p>
</article>

<!-- Elevated, l padding (hero) -->
<article class="creo-card" data-variant="elevated" data-padding="l">
  <h2>Feature</h2>
  <p>...</p>
</article>

<!-- Outlined, interactive -->
<article class="creo-card" data-variant="outlined" data-interactive="true">
  <a href="#">Open ticket</a>
</article>`

type CardVariant = 'default' | 'elevated' | 'outlined'
type CardPadding = 's' | 'm' | 'l'

const CARDS_GRID = 'cu-row cu-gap-s cu-center docs-preview-grid docs-preview-grid--cards'

export default function Card() {
  return (
    <ComponentDoc
      title="Card"
      lead="関連するコンテンツを視覚的に束ねる container です。Creo aesthetic の「柔らかく気持ちいい」を最も体現する要素であり、radius / shadow / padding で心地よい余白を表現します。"
      playgroundHint="playground card の variant / padding / interactive / title / body を即時編集できます。"
      preview={
        <>
          <CardLivePreview />
          <PreviewGroup label="Variants" class={CARDS_GRID}>
            <article class="creo-card" data-variant="default">
              <h4 style="margin: 0 0 8px 0; font-size: var(--typography-title-card); font-weight: var(--typography-weight-bold); line-height: var(--typography-line-height-tight);">
                Default
              </h4>
              <p style="margin: 0; font-size: var(--typography-size-s); color: var(--color-text-secondary);">
                surface bg + 1px border の構成です。group content に使います。
              </p>
            </article>
            <article class="creo-card" data-variant="elevated">
              <h4 style="margin: 0 0 8px 0; font-size: var(--typography-title-card); font-weight: var(--typography-weight-bold); line-height: var(--typography-line-height-tight);">
                Elevated
              </h4>
              <p style="margin: 0; font-size: var(--typography-size-s); color: var(--color-text-secondary);">
                + shadow.m で前面に浮かび上がる表現です。
              </p>
            </article>
            <article class="creo-card" data-variant="outlined">
              <h4 style="margin: 0 0 8px 0; font-size: var(--typography-title-card); font-weight: var(--typography-weight-bold); line-height: var(--typography-line-height-tight);">
                Outlined
              </h4>
              <p style="margin: 0; font-size: var(--typography-size-s); color: var(--color-text-secondary);">
                transparent bg + 1.5px border の軽量な grouping です。
              </p>
            </article>
          </PreviewGroup>
          <PreviewGroup label="Paddings" class={CARDS_GRID}>
            <article class="creo-card" data-padding="s">
              <code style="font-family: var(--typography-family-sans); font-size: var(--typography-size-xs);">
                data-padding="s"
              </code>
            </article>
            <article class="creo-card" data-padding="m">
              <code style="font-family: var(--typography-family-sans); font-size: var(--typography-size-xs);">
                data-padding="m"
              </code>
            </article>
            <article class="creo-card" data-padding="l">
              <code style="font-family: var(--typography-family-sans); font-size: var(--typography-size-xs);">
                data-padding="l"
              </code>
            </article>
          </PreviewGroup>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      doList={[
        'default は主要な group content に使います。',
        'elevated は float / popover のような前面 content に使います。',
        'outlined は軽量な grouping（filter chip group 等）に使います。',
        'padding は content 密度に応じて選びます（dense → s、hero → l）。',
      ]}
      dontList={[
        'elevated を同じ面で複数並べないでください（奥行きが崩れます）。',
        'card の中に card を深く入れ子にしないでください（concentric radius が破綻します）。',
        <>
          card 自体を <code>role="button"</code> にしないでください（内部に interactive
          要素を配置します）。
        </>,
      ]}
      code={CODE}
    />
  )
}

function CardLivePreview() {
  const [variant, setVariant] = createSignal<CardVariant>('default')
  const [padding, setPadding] = createSignal<CardPadding>('m')
  const [interactive, setInteractive] = createSignal(false)
  const [title, setTitle] = createSignal('Card title')
  const [body, setBody] = createSignal(
    '説明文をここに入力します。token-driven により radius / shadow / padding が一貫して保たれます。',
  )

  const binders = [
    bind({
      target: signalTarget('card.variant', variant, (v) => setVariant(v as CardVariant)),
      control: select(['default', 'elevated', 'outlined'] as const),
      placement: { semantic: 'tool', group: 'card', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('card.padding', padding, (v) => setPadding(v as CardPadding)),
      control: select(['s', 'm', 'l'] as const),
      placement: { semantic: 'tool', group: 'card', label: 'Padding', order: 2 },
    }),
    bind({
      target: signalTarget('card.interactive', interactive, setInteractive),
      control: boolean({ variant: 'switch' }),
      placement: { semantic: 'tool', group: 'card', label: 'Interactive (hover)', order: 3 },
    }),
    bind({
      target: signalTarget('card.title', title, setTitle),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Title', order: 1 },
    }),
    bind({
      target: signalTarget('card.body', body, setBody),
      control: string('textarea'),
      placement: { semantic: 'tool', group: 'content', label: 'Body', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'card-live-preview' })

  return (
    <EditorPlayground>
      <article
        ref={selectable}
        class="creo-card"
        data-variant={variant()}
        data-padding={padding()}
        data-interactive={interactive() ? 'true' : undefined}
      >
        <h3
          style={{
            margin: '0 0 8px 0',
            'font-size': 'var(--typography-title-card)',
            'font-weight': 'var(--typography-weight-bold)',
            'line-height': 'var(--typography-line-height-tight)',
          }}
        >
          {title()}
        </h3>
        <p
          style={{
            margin: 0,
            'font-size': 'var(--typography-size-s)',
            color: 'var(--color-text-secondary)',
          }}
        >
          {body()}
        </p>
      </article>
    </EditorPlayground>
  )
}
