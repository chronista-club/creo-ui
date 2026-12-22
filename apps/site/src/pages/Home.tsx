import { defaultPersona } from '@chronista-club/creo-character'
import { CreoCharacterSvg } from '@chronista-club/creo-character/solid'
import { CUButton } from '@chronista-club/creo-ui/controls'
import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import { PresenceStage } from '@chronista-club/creo-ui-rhythm/solid'
import { createSignal, For } from 'solid-js'
import { A } from '../ui/RouterLink'

type InstallTab = 'web' | 'motion' | 'swift' | 'rust'

const INSTALL_SNIPPETS: Record<InstallTab, { label: string; code: string }> = {
  web: {
    label: 'Web',
    code: `bun add @chronista-club/creo-ui solid-js
bun add @chronista-club/creo-ui-editor-host   # Headless Editor Mode
bun add @chronista-club/creo-ui-icons-web     # Iconify + 共有 70 アイコン`,
  },
  motion: {
    label: 'Shell / Rhythm / Character',
    code: `bun add @chronista-club/creo-ui-layout        # 2D Pane Engine + PaneStage
bun add @chronista-club/creo-ui-frame         # 3D Frame / FLIP / Spring / Timeline
bun add @chronista-club/creo-ui-rhythm        # 共通拍動 / PresenceStage
bun add @chronista-club/creo-character        # CreoPersona v1 (SVG / Three / Solid)`,
  },
  swift: {
    label: 'Apple (SPM)',
    code: `// Package.swift
.package(url: "https://github.com/chronista-club/creo-ui", branch: "main")`,
  },
  rust: {
    label: 'Rust',
    code: `# Cargo.toml
creo-ui = "0.12.0"            # zero-dep tokens + 8 CreoTheme
# opt-in: features = ["kdl"]  # KDL theme parser`,
  },
}

const FEATURES = [
  {
    title: 'Ecosystem Map (12 pkg)',
    body: 'Web コア・Shells・Rhythm・Character・Icons・Apple SwiftUI・Rust・GPUI・Inspector の全体像と選び方を 1 枚にまとめました。',
    href: '/ecosystem',
    cta: 'Ecosystem map →',
  },
  {
    title: 'App Layout（画面の枠組み）',
    body: 'このサイト自体も CUEdgeShell・CURail・CUPageShell 上で動作しています。上下左右の枠と本文領域を揃えて組めます。',
    href: '/packages/shells',
    cta: 'App Layout →',
  },
  {
    title: 'Theme Protocol (KDL) & 8 Themes',
    body: 'protocol/themes/*.kdl（5 色パレット + roles）を単一ソースに、Web / Swift / Rust / GPUI へ 8 テーマを自動生成します。',
    href: '/foundations/theming',
    cta: 'Theming →',
  },
  {
    title: 'Rhythm & Frame Motion',
    body: '単一 RAF 時計の拍動（PresenceStage）と 3D Frame / FLIP / spring で、静かさと連続性を両立します。',
    href: '/packages/rhythm',
    cta: 'Rhythm & Presence →',
  },
  {
    title: 'Editor Mode & Inspector',
    body: 'Content 非侵襲の Headless オーバーレイと Editor Link により、稼働中の surface を外部 Inspector からライブ編集できます。',
    href: '/concepts/editor-mode',
    cta: 'Editor Mode →',
  },
  {
    title: 'Creo Character',
    body: 'CreoPersona v1 から SVG / Three.js / Solid エディタまで共通人格のキャラクターを再現できます。',
    href: '/packages/character',
    cta: 'Character →',
  },
] as const

export default function Home() {
  const [installTab, setInstallTab] = createSignal<InstallTab>('web')

  return (
    <>
      <section class="docs-hero">
        <div class="docs-hero-copy">
          <p class="docs-hero-eyebrow">Design System · 12 Packages</p>
          <h1 class="docs-hero-title">
            Tokens, shells, motion, and components — for the Creo ecosystem.
          </h1>
          <p class="docs-hero-lead">
            creo-ui は、<strong>Creo エコシステムが利用する各プラットフォーム</strong>
            へ、単一のトークンとデザイン言語を届けるデザインシステムです。Editor Mode protocol
            により、稼働中の surface 上でデザインをそのままライブ編集できます。
          </p>
          <div class="cu-row cu-wrap cu-gap-s docs-hero-cta">
            <CUButton as={A} variant="primary" href="/ecosystem">
              <CreoIcon name={SHARED.compass} size={16} />
              Ecosystem map
            </CUButton>
            <CUButton as={A} variant="secondary" href="/getting-started">
              Get started
            </CUButton>
            <CUButton as={A} variant="ghost" href="/components">
              Components
            </CUButton>
          </div>
        </div>

        {/* Live surface — 実 creo-ui 部品 + CreoCharacterSvg の生きたショーケース */}
        <div class="docs-hero-surface" aria-hidden="true">
          <div class="docs-hero-surface-glow" />
          <div class="cu-col cu-gap-s docs-hero-floats">
            <article
              class="cu-col cu-gap-s creo-card docs-hero-float docs-hero-float--card"
              data-variant="elevated"
            >
              <div class="cu-row cu-center cu-gap-s docs-hero-float-head">
                <div class="docs-hero-cameo">
                  <CreoCharacterSvg persona={defaultPersona} ariaLabel="Creo preview" />
                </div>
                <div class="docs-hero-float-titles">
                  <div class="docs-hero-float-title">creo-ui ecosystem</div>
                  <div class="docs-hero-float-sub">KDL · Shells · Rhythm · Character</div>
                </div>
                <span class="creo-badge" data-variant="brand">
                  live
                </span>
              </div>
              <div class="cu-row cu-wrap cu-gap-xs">
                <span class="creo-badge" data-variant="success">
                  8 themes
                </span>
                <span class="creo-badge" data-variant="info">
                  70 icons
                </span>
                <span class="creo-badge" data-variant="warning">
                  12 packages
                </span>
              </div>
            </article>

            <div class="docs-hero-float docs-hero-float--actions">
              <span class="creo-badge" data-variant="brand">
                CUEdgeShell
              </span>
              <span class="creo-badge" data-variant="info">
                PresenceStage
              </span>
            </div>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">全体構造（単一ソース → 各環境）</h2>
        <div class="docs-flow-band">
          <div class="docs-flow-node" data-tier="ssot">
            <strong>KDL / DTCG / SVG</strong>
            <span class="docs-pkg-code">protocol/ · tokens/ · icons/</span>
          </div>
          <div class="docs-flow-node">
            <strong>Web (SolidJS 2 + CSS)</strong>
            <span class="docs-pkg-code">core · shells · layout · frame · rhythm · character</span>
          </div>
          <div class="docs-flow-node">
            <strong>Apple &amp; Rust</strong>
            <span class="docs-pkg-code">CreoUI (SPM) · creo-ui · gpui · inspector</span>
          </div>
        </div>
      </section>

      <section class="docs-features">
        <h2 class="docs-section-title">Explore creo-ui</h2>
        <div class="docs-features-grid">
          <For each={FEATURES}>
            {(f) => (
              <article class="docs-feature-card">
                <h3>{f.title}</h3>
                <p>{f.body}</p>
                <A class="docs-feature-cta" href={f.href}>
                  {f.cta}
                </A>
              </article>
            )}
          </For>
        </div>
      </section>

      <section class="docs-quick-install">
        <h2 class="docs-section-title">Install</h2>
        <div class="cu-row cu-wrap cu-gap-xs" style={{ 'margin-bottom': 'var(--spacing-s)' }}>
          <For each={['web', 'motion', 'swift', 'rust'] as const}>
            {(id) => (
              <CUButton
                variant={installTab() === id ? 'primary' : 'secondary'}
                size="s"
                pressed={installTab() === id}
                onClick={() => setInstallTab(id)}
              >
                {INSTALL_SNIPPETS[id].label}
              </CUButton>
            )}
          </For>
        </div>
        <PresenceStage
          activeKey={installTab}
          render={(key) => (
            <pre class="docs-code" style={{ margin: 0 }}>
              <code>{INSTALL_SNIPPETS[key].code}</code>
            </pre>
          )}
        />
        <p class="docs-quick-install-note" style={{ 'margin-top': 'var(--spacing-s)' }}>
          詳しい導入手順は <A href="/getting-started">Getting started</A>、パッケージの選び方は{' '}
          <A href="/ecosystem">Ecosystem map</A> を参照してください。
        </p>
      </section>
    </>
  )
}
