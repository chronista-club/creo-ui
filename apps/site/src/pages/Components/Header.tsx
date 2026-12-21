import {
  bind,
  select,
  signalTarget,
  string,
  useEditorSelectable,
} from '@chronista-club/creo-ui-editor-host'
import { createSignal } from 'solid-js'
import { ComponentDoc, DocSection, EditorPlayground } from '../../ui/ComponentDoc'

const PROPS = [
  {
    attr: 'data-variant',
    values: 'default / marketing',
    def: 'default',
    meaning: 'default = product app header (slim)、 marketing = landing page header (大胆)',
  },
  {
    attr: 'data-sticky',
    values: '"true"',
    def: '—',
    meaning: 'scroll 中も top 固定、 navigation 常時可視',
  },
  {
    attr: 'data-elevation',
    values: 'none / default (shadow.s)',
    def: 'default',
    meaning: 'header 下端の shadow / border、 page との視覚分離',
  },
] as const

const TOKENS = [
  { slot: 'background', token: 'color.surface.surface' },
  { slot: 'border-bottom (default)', token: 'color.surface.border 1px' },
  { slot: 'shadow (default elevation)', token: 'shadow.s' },
  { slot: 'logo size', token: '24px (default) / 32px (marketing)' },
  { slot: 'padding (default)', token: 'spacing.s × spacing.m' },
  { slot: 'padding (marketing)', token: 'spacing.m × spacing.l' },
  { slot: 'gap (logo / nav / actions)', token: 'spacing.m' },
  { slot: 'sticky z-index', token: '50 (above page content、 below modals)' },
] as const

const CODE = `<header class="creo-header" data-sticky="true">
  <div class="creo-header-logo">
    <a href="/" aria-label="creo-ui、 home へ">✨ creo-ui</a>
  </div>
  <nav class="creo-header-nav" aria-label="primary">
    <a href="/docs">Docs</a>
    <a href="/components">Components</a>
    <a href="/blog">Blog</a>
  </nav>
  <div class="creo-header-actions">
    <button type="button" class="creo-btn" data-variant="ghost">Sign in</button>
    <button type="button" class="creo-btn" data-variant="primary">Sign up</button>
  </div>
</header>

<!-- Marketing variant -->
<header class="creo-header" data-variant="marketing">
  ...
</header>

<!-- Flat (no shadow / border) -->
<header class="creo-header" data-elevation="none">
  ...
</header>`

type HeaderVariant = 'default' | 'marketing'
type HeaderElevation = 'default' | 'none'

export default function Header() {
  return (
    <ComponentDoc
      title="Header"
      lead="page 上部の navigation bar であり、logo / nav / actions の 3-slot ViewBuilder で構成します。default variant は product app 向けの slim な構成、marketing variant は landing page 向けの大胆な layout です。sticky 指定で scroll 中も上部に固定でき、elevation で page 本体との視覚的な分離を行います。"
      playgroundHint="playground header の variant / elevation / logo / CTA label を即時編集できます。"
      preview={
        <>
          <HeaderLivePreview />
          <div class="docs-preview-row-label">Default (product app)</div>
          <header class="creo-header" style={{ position: 'static' }}>
            <div class="creo-header-logo">creo-ui</div>
            <nav class="creo-header-nav">
              <a href="#home">Home</a>
              <a href="#docs">Docs</a>
              <a href="#blog">Blog</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="ghost" data-size="s">
                Sign in
              </button>
              <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                Sign up
              </button>
            </div>
          </header>

          <div class="docs-preview-row-label">Marketing variant</div>
          <header class="creo-header" data-variant="marketing" style={{ position: 'static' }}>
            <div class="creo-header-logo">✨ creo-ui</div>
            <nav class="creo-header-nav">
              <a href="#features">Features</a>
              <a href="#pricing">Pricing</a>
              <a href="#docs">Docs</a>
              <a href="#blog">Blog</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="ghost">
                Sign in
              </button>
              <button type="button" class="creo-btn" data-variant="primary">
                Get started
              </button>
            </div>
          </header>

          <div class="docs-preview-row-label">No elevation (flat)</div>
          <header class="creo-header" data-elevation="none" style={{ position: 'static' }}>
            <div class="creo-header-logo">Flat</div>
            <nav class="creo-header-nav">
              <a href="#a">Item</a>
            </nav>
            <div class="creo-header-actions">
              <button type="button" class="creo-btn" data-variant="primary" data-size="s">
                Action
              </button>
            </div>
          </header>
        </>
      }
      props={PROPS}
      tokens={TOKENS}
      beforeAccessibility={
        <DocSection title="3-slot 構造">
          <ul class="docs-bullet-list">
            <li>
              <strong>logo</strong>（left）— brand identity を配置し、home への link とします。
            </li>
            <li>
              <strong>nav</strong>（center）— primary navigation として 3〜7 項目の link
              群を配置します。
            </li>
            <li>
              <strong>actions</strong>（right）— sign-in / cart / search / user menu などの CTA
              を配置します。
            </li>
            <li>
              mobile では nav を折り畳み、hamburger button から drawer や popover で展開します。
            </li>
          </ul>
        </DocSection>
      }
      accessibility={[
        <>
          wrapper には page-level の <code>&lt;header&gt;</code>、nav 部分には{' '}
          <code>&lt;nav aria-label="primary"&gt;</code> を使います。
        </>,
        <>
          logo link には <code>aria-label</code>（「creo-ui、home へ」等）を付けます。
        </>,
        'sticky 時の z-index は modal / drawer の下、page content の上になるよう設計しています。',
        'nav 項目数は 7 個以下に留め、8 個以上になる場合は "More" menu に折り畳みます。',
        'mobile breakpoint では nav を hamburger menu へ切り替えます。',
      ]}
      code={CODE}
    />
  )
}

function HeaderLivePreview() {
  const [variant, setVariant] = createSignal<HeaderVariant>('default')
  const [elevation, setElevation] = createSignal<HeaderElevation>('default')
  const [logo, setLogo] = createSignal('✨ creo-ui')
  const [ctaLabel, setCtaLabel] = createSignal('Sign up')

  const binders = [
    bind({
      target: signalTarget('header.variant', variant, (v) => setVariant(v as HeaderVariant)),
      control: select(['default', 'marketing'] as const),
      placement: { semantic: 'tool', group: 'header', label: 'Variant', order: 1 },
    }),
    bind({
      target: signalTarget('header.elevation', elevation, (v) =>
        setElevation(v as HeaderElevation),
      ),
      control: select(['default', 'none'] as const),
      placement: { semantic: 'tool', group: 'header', label: 'Elevation', order: 2 },
    }),
    bind({
      target: signalTarget('header.logo', logo, setLogo),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'Logo', order: 1 },
    }),
    bind({
      target: signalTarget('header.cta', ctaLabel, setCtaLabel),
      control: string('input'),
      placement: { semantic: 'tool', group: 'content', label: 'CTA label', order: 2 },
    }),
  ]

  const selectable = useEditorSelectable({ binders, id: 'header-live-preview' })

  return (
    <EditorPlayground>
      <header
        ref={selectable}
        class="creo-header"
        data-variant={variant() === 'marketing' ? 'marketing' : undefined}
        data-elevation={elevation() === 'none' ? 'none' : undefined}
        style={{ position: 'static', width: '100%' }}
      >
        <div class="creo-header-logo">{logo()}</div>
        <nav class="creo-header-nav">
          <a href="#home">Home</a>
          <a href="#docs">Docs</a>
          <a href="#blog">Blog</a>
        </nav>
        <div class="creo-header-actions">
          <button type="button" class="creo-btn" data-variant="ghost" data-size="s">
            Sign in
          </button>
          <button type="button" class="creo-btn" data-variant="primary" data-size="s">
            {ctaLabel()}
          </button>
        </div>
      </header>
    </EditorPlayground>
  )
}
