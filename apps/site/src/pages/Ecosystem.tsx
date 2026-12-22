import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons-web'
import { For } from 'solid-js'
import characterPkg from '../../../../packages/character/package.json'
import corePkg from '../../../../packages/core/package.json'
import editorHostPkg from '../../../../packages/editor-host/package.json'
import framePkg from '../../../../packages/frame/package.json'
import iconsWebPkg from '../../../../packages/icons-web/package.json'
import layoutPkg from '../../../../packages/layout/package.json'
import rhythmPkg from '../../../../packages/rhythm/package.json'
import visionPkg from '../../../../packages/vision/package.json'
import { A } from '../ui/RouterLink'

const PACKAGES = [
  {
    dir: 'packages/core',
    name: corePkg.name,
    version: `v${corePkg.version}`,
    platform: 'Web',
    role: 'CSS トークン・34 基本部品・Utilities・Shells・Controls（SolidJS 2）',
    href: '/components',
  },
  {
    dir: 'packages/editor-host',
    name: editorHostPkg.name,
    version: `v${editorHostPkg.version}`,
    platform: 'Web',
    role: 'Headless Editor Mode ランタイム・バインディング・Editor Link',
    href: '/concepts/editor-mode',
  },
  {
    dir: 'packages/layout',
    name: layoutPkg.name,
    version: `v${layoutPkg.version}`,
    platform: 'Web',
    role: '2D Pane レイアウトエンジン + Solid PaneStage',
    href: '/lab/layout',
  },
  {
    dir: 'packages/frame',
    name: framePkg.name,
    version: `v${framePkg.version}`,
    platform: 'Web',
    role: '3D Frame / FLIP / Spring / Timeline モーション基盤',
    href: '/concepts/frame-system',
  },
  {
    dir: 'packages/rhythm',
    name: rhythmPkg.name,
    version: `v${rhythmPkg.version}`,
    platform: 'Web',
    role: '共通拍動・Presence・2 段アンカー遷移（PresenceStage）',
    href: '/packages/rhythm',
  },
  {
    dir: 'packages/character',
    name: characterPkg.name,
    version: `v${characterPkg.version}`,
    platform: 'Web',
    role: 'CreoPersona v1・直交感情/注意エンジン・Three.js/SVG・Solid エディタ',
    href: '/packages/character',
  },
  {
    dir: 'packages/icons-web',
    name: iconsWebPkg.name,
    version: `v${iconsWebPkg.version}`,
    platform: 'Web',
    role: 'Iconify 連携 CreoIcon + 共有 70 アイコンカタログ',
    href: '/icons',
  },
  {
    dir: 'packages/vision',
    name: visionPkg.name,
    version: 'unreleased',
    platform: 'Web',
    role: 'MediaPipe + One-Euro Filter による視線・ハンド入力（未公開）',
    href: '/lab/vision',
  },
  {
    dir: 'packages/swift',
    name: 'CreoUI (SPM)',
    version: 'Package.swift',
    platform: 'Apple',
    role: '8 テーマ + SwiftUI 基本部品・Shells・CUPinnableTabBar・Rhythm・70 アイコン',
    href: '/packages/native',
  },
  {
    dir: 'packages/rust',
    name: 'creo-ui (crates.io)',
    version: 'v0.12.0',
    platform: 'Rust',
    role: 'トークン定数・8 CreoTheme・ratatui / egui / kdl feature（既定 zero-dep）',
    href: '/packages/native',
  },
  {
    dir: 'packages/gpui',
    name: 'creo-ui-gpui',
    version: 'v0.1.0',
    platform: 'Rust / GPUI',
    role: 'GPUI 0.3 GUI 部品層（15 プリミティブ・Shells・CreoRack・EditorHost）',
    href: '/packages/native',
  },
  {
    dir: 'packages/inspector',
    name: 'creo-ui-inspector',
    version: 'v0.1.0',
    platform: 'Rust / GPUI',
    role: '単体 Inspector アプリ（ROTO / LPD8 / nanoKONTROL2・Editor Link）',
    href: '/packages/native',
  },
] as const

const CHOICES = [
  {
    goal: 'まず Web アプリに統一された見た目と部品を入れる',
    pick: '@chronista-club/creo-ui',
    note: 'tokens.css + components.css + shells',
    href: '/getting-started',
  },
  {
    goal: 'アプリの画面の枠組み（上下左右の帯・本文）を揃える',
    pick: 'App Layout（CUEdgeShell / CURail / CUPageShell）',
    note: 'Components › Layout 内に収録・ライブ操作付き',
    href: '/packages/shells',
  },
  {
    goal: 'タブや画面切替に共通の拍動と滑らかな受け渡しを加える',
    pick: '@chronista-club/creo-ui-rhythm',
    note: '+ @chronista-club/creo-ui-frame',
    href: '/packages/rhythm',
  },
  {
    goal: 'Apple（macOS / iOS）や Rust（TUI / egui / GPUI）で同じテーマを使う',
    pick: 'CreoUI (SPM)',
    note: 'creo-ui (crates.io) / creo-ui-gpui',
    href: '/packages/native',
  },
  {
    goal: '稼働中の画面を壊さずにトークンやパラメータをライブ調整する',
    pick: '@chronista-club/creo-ui-editor-host',
    note: '+ creo-inspector',
    href: '/concepts/editor-mode',
  },
  {
    goal: '同じ人格・造形のキャラクターをアプリ横断で出す',
    pick: '@chronista-club/creo-character',
    note: 'SVG / Three.js / Solid エディタ',
    href: '/packages/character',
  },
] as const

export default function Ecosystem() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Start · Ecosystem</p>
        <h1>Ecosystem map — 12 packages, 1 design language</h1>
        <p class="docs-page-lead">
          creo-ui は、単一のソース（テーマ KDL・トークン JSON・共有アイコン SVG）から Web・Apple・
          Rust（TUI / egui / GPUI）へ広がる 12 パッケージの集合体です。このページでは全体の流れと、
          目的に応じた選び方を 1 枚で確認できます。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">単一ソースからの生成フロー</h2>
        <div class="docs-flow-band">
          <div class="docs-flow-node" data-tier="ssot">
            <span class="creo-badge" data-variant="brand" data-size="s">
              SSOT
            </span>
            <strong>protocol/themes/*.kdl</strong>
            <span class="docs-pkg-code">5 色パレット (c1..c5) + semantic roles</span>
          </div>
          <div class="docs-flow-node" data-tier="ssot">
            <span class="creo-badge" data-variant="brand" data-size="s">
              SSOT
            </span>
            <strong>{'tokens/**/*.json'}</strong>
            <span class="docs-pkg-code">5-tier 尺度 (xs/s/m/l/xl)・motion・rhythm</span>
          </div>
          <div class="docs-flow-node" data-tier="ssot">
            <span class="creo-badge" data-variant="brand" data-size="s">
              SSOT
            </span>
            <strong>icons/catalog.json</strong>
            <span class="docs-pkg-code">共有 70 SVG カタログ（Web / Swift / GPUI）</span>
          </div>
          <div class="docs-flow-node">
            <span class="creo-badge" data-variant="info" data-size="s">
              Pipeline
            </span>
            <strong>Style Dictionary v5 + 変換器</strong>
            <span class="docs-pkg-code">CSS / SwiftUI / Rust / GPUI へ自動生成</span>
          </div>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">目的別の選び方</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell" scope="col">
                  やりたいこと
                </th>
                <th class="creo-table-cell" scope="col">
                  最初に手に取るもの
                </th>
                <th class="creo-table-cell" scope="col">
                  入口
                </th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={CHOICES}>
                {(c) => (
                  <tr class="creo-table-row">
                    <td class="creo-table-cell">{c.goal}</td>
                    <td class="creo-table-cell">
                      <code>{c.pick}</code>
                      <div class="docs-pkg-code">{c.note}</div>
                    </td>
                    <td class="creo-table-cell">
                      <A href={c.href}>開く →</A>
                    </td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">全 12 パッケージ一覧</h2>
        <div class="docs-grid-auto">
          <For each={PACKAGES}>
            {(p) => (
              <article class="creo-card docs-pkg-card" data-variant="outlined" data-padding="m">
                <div class="docs-pkg-meta">
                  <span class="creo-badge" data-variant="info" data-size="s">
                    {p.platform}
                  </span>
                  <span class="creo-badge" data-size="s">
                    {p.version}
                  </span>
                </div>
                <h3 style={{ margin: '4px 0 0', 'font-size': 'var(--typography-title-card)' }}>
                  {p.name}
                </h3>
                <code class="docs-pkg-code">{p.dir}</code>
                <p style={{ margin: '4px 0 auto', color: 'var(--color-text-secondary)' }}>
                  {p.role}
                </p>
                <div style={{ 'padding-top': 'var(--spacing-xs)' }}>
                  <A class="cu-row cu-center cu-gap-xs" href={p.href}>
                    <span>詳しく見る</span>
                    <CreoIcon name={SHARED.arrowRight} size={14} />
                  </A>
                </div>
              </article>
            )}
          </For>
        </div>
      </section>
    </>
  )
}
