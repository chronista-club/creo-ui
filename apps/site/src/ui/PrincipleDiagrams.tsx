import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { BRAND } from '@chronista-club/creo-ui-icons/registry/brand'
import { For } from 'solid-js'
import {
  MARGIN_PX,
  MARGIN_VAL,
  RADIUS_PX,
  RADIUS_VAL,
  SPACING_PX,
  SPACING_VAL,
} from './token-values'

const TIER_STEPS = [
  { key: 'xs', px: 10, role: '最小', inComponent: false, isDefault: false },
  { key: 's', px: 18, role: 'コンパクト', inComponent: true, isDefault: false },
  { key: 'm', px: 28, role: '標準（既定）', inComponent: true, isDefault: true },
  { key: 'l', px: 40, role: 'ゆったり', inComponent: true, isDefault: false },
  { key: 'xl', px: 54, role: '最大', inComponent: false, isDefault: false },
] as const

/** 原則 01: 5 段階のサイズ体系 (xs / s / m / l / xl) + 両端の特殊値 */
export function FiveTierDiagram() {
  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-tiers">
        <div class="docs-pdiag-special">
          <span class="docs-pdiag-special-tag">特殊値</span>
          <code>none</code>
          <small>0px リセット</small>
        </div>

        <div class="docs-pdiag-tier-core">
          <div class="docs-pdiag-tier-bars">
            <For each={TIER_STEPS}>
              {(step) => (
                <div
                  class="docs-pdiag-tier-col"
                  data-default={step.isDefault ? 'true' : undefined}
                  data-comp={step.inComponent ? 'true' : undefined}
                >
                  <div class="docs-pdiag-tier-bar-Area">
                    <div class="docs-pdiag-tier-bar" style={{ height: `${step.px}px` }} />
                  </div>
                  <code class="docs-pdiag-tier-key">{step.key}</code>
                  <span class="docs-pdiag-tier-role">{step.role}</span>
                </div>
              )}
            </For>
          </div>
          <div class="docs-pdiag-tier-bracket">
            <span>
              部品の <code>size</code> 属性は中央 3 段（<code>s / m / l</code>）を抜粋
            </span>
          </div>
        </div>

        <div class="docs-pdiag-special">
          <span class="docs-pdiag-special-tag">特殊値</span>
          <code>full</code>
          <small>ピル・円形</small>
        </div>
      </div>
    </div>
  )
}

const SPACING_MARGIN_DATA: readonly {
  tier: string
  s: number
  m: number
  knot?: boolean
}[] = [
  { tier: 'xs', s: SPACING_PX.xs, m: MARGIN_PX.xs },
  { tier: 's', s: SPACING_PX.s, m: MARGIN_PX.s },
  { tier: 'm', s: SPACING_PX.m, m: MARGIN_PX.m, knot: true },
  { tier: 'l', s: SPACING_PX.l, m: MARGIN_PX.l },
  { tier: 'xl', s: SPACING_PX.xl, m: MARGIN_PX.xl },
]

/** 原則 02: Spacing（要素間・密）と Margin（セクション間・疎）の結節と発散 */
export function SpacingMarginDiagram() {
  const max = MARGIN_PX.xl
  return (
    <div class="docs-pdiag docs-pdiag-2col">
      {/* 左: m=16px で結節し l/xl で開くスケール比較 */}
      <div class="docs-pdiag-panel">
        <div class="docs-pdiag-panel-head">
          <span>スケールの結節と発散</span>
          <span class="docs-pdiag-legend-inline">
            <i class="is-spacing" /> spacing
            <i class="is-margin" /> margin
          </span>
        </div>
        <div class="docs-pdiag-sm-rows">
          <For each={SPACING_MARGIN_DATA}>
            {(row) => (
              <div class="docs-pdiag-sm-row" data-knot={row.knot ? 'true' : undefined}>
                <code class="docs-pdiag-sm-tier">{row.tier}</code>
                <div class="docs-pdiag-sm-bars">
                  <div class="docs-pdiag-sm-track">
                    <div
                      class="docs-pdiag-sm-fill is-spacing"
                      style={{ width: `${(row.s / max) * 100}%` }}
                    />
                    <span>{row.s}px</span>
                  </div>
                  <div class="docs-pdiag-sm-track">
                    <div
                      class="docs-pdiag-sm-fill is-margin"
                      style={{ width: `${(row.m / max) * 100}%` }}
                    />
                    <span>
                      {row.m}px{row.knot ? '（結節点）' : ''}
                    </span>
                  </div>
                </div>
              </div>
            )}
          </For>
        </div>
      </div>

      {/* 右: 画面上のどこに効くかの空間図 */}
      <div class="docs-pdiag-panel">
        <div class="docs-pdiag-panel-head">
          <span>画面内での役割の違い</span>
        </div>
        <div class="docs-pdiag-anatomy">
          <div class="docs-pdiag-anatomy-sec">
            <div class="docs-pdiag-anatomy-title">セクション A（カード内部）</div>
            <div class="docs-pdiag-anatomy-siblings">
              <span>入力欄 1</span>
              <div class="docs-pdiag-gap-chip is-spacing">spacing.s / m（要素同士のまとまり）</div>
              <span>入力欄 2</span>
            </div>
          </div>
          <div class="docs-pdiag-gap-chip is-margin">margin.l / xl（話題の切り替わり・呼吸）</div>
          <div class="docs-pdiag-anatomy-sec">
            <div class="docs-pdiag-anatomy-title">セクション B（次のブロック）</div>
          </div>
        </div>
      </div>
    </div>
  )
}

const ALIAS_PAIRS = [
  {
    base: 'spacing.xs',
    val: SPACING_VAL.xs,
    alias: 'layout.gap.tight',
    intent: 'アイコンと文字・タグ列',
  },
  {
    base: 'spacing.m',
    val: SPACING_VAL.m,
    alias: 'layout.gap.sibling',
    intent: 'フォーム項目・カード並び',
  },
  {
    base: 'margin.l',
    val: MARGIN_VAL.l,
    alias: 'layout.gap.section',
    intent: 'セクション同士の区切り',
  },
  {
    base: 'margin.xl',
    val: MARGIN_VAL.xl,
    alias: 'layout.gap.page',
    intent: 'ヒーローと本文・大区切り',
  },
] as const

/** 原則 03: 基本トークン（実数値）と意味エイリアス（意図）の二層構造 */
export function TokenAliasDiagram() {
  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-alias-head">
        <span>第1層：基本トークン（実数値の管理）</span>
        <span>参照解決</span>
        <span>第2層：意味エイリアス（UI での意図指定）</span>
      </div>
      <div class="docs-pdiag-alias-list">
        <For each={ALIAS_PAIRS}>
          {(item) => (
            <div class="docs-pdiag-alias-row">
              <div class="docs-pdiag-alias-base">
                <code>{item.base}</code>
                <span>{item.val}</span>
              </div>
              <div class="docs-pdiag-alias-arrow" aria-hidden="true">
                <code>{`{${item.base}}`}</code>
                <span>→</span>
              </div>
              <div class="docs-pdiag-alias-sem">
                <code>{item.alias}</code>
                <span>{item.intent}</span>
              </div>
            </div>
          )}
        </For>
      </div>
    </div>
  )
}

/** 原則 04: 同心円の角丸 (子 radius = 親 radius - 親 padding) */
export function ConcentricDiagram() {
  return (
    <div class="docs-pdiag docs-pdiag-2col">
      {/* Bad: 親子で同じ角丸 */}
      <div class="docs-pdiag-panel is-muted">
        <div class="docs-pdiag-panel-head">
          <span class="docs-pdiag-status is-bad">NG：親子に同じ角丸を指定</span>
          <code>親 22px / 子 22px</code>
        </div>
        <div class="docs-pdiag-corner-stage">
          <svg viewBox="0 0 220 124" class="docs-pdiag-corner-svg">
            <title>親子で同じ角丸を指定した不均一な余白の例</title>
            {/* 親の外枠 */}
            <path
              d="M 24 112 L 24 44 A 28 28 0 0 1 52 16 L 204 16"
              class="docs-pdiag-stroke-outer"
            />
            {/* 子に親と同じ R=28 を当てると角の斜め余白が膨らみ不揃いになる */}
            <path d="M 46 112 L 46 66 A 28 28 0 0 1 74 38 L 204 38" class="docs-pdiag-stroke-bad" />
            <circle cx="52" cy="44" r="2.5" class="docs-pdiag-center-dot" />
            <circle cx="74" cy="66" r="2.5" class="docs-pdiag-center-bad" />
            <text x="86" y="84" class="docs-pdiag-svg-note">
              円の中心がズレて角が不自然に浮く
            </text>
          </svg>
        </div>
      </div>

      {/* Good: R_child = R_parent - Padding */}
      <div class="docs-pdiag-panel is-good">
        <div class="docs-pdiag-panel-head">
          <span class="docs-pdiag-status is-ok">OK：同心円（子 R = 親 R − 余白 P）</span>
          <code>{`${RADIUS_VAL.xl} − ${SPACING_VAL.m} = ${RADIUS_PX.xl - SPACING_PX.m}px`}</code>
        </div>
        <div class="docs-pdiag-corner-stage">
          <svg viewBox="0 0 220 124" class="docs-pdiag-corner-svg">
            <title>同心円で中心が一致した均一な余白の例</title>
            {/* 親 R=34, 余白 P=22, 子 r=12（中心 (58, 50) を共有） */}
            <path
              d="M 24 112 L 24 50 A 34 34 0 0 1 58 16 L 204 16"
              class="docs-pdiag-stroke-outer"
            />
            <path d="M 46 112 L 46 50 A 12 12 0 0 1 58 38 L 204 38" class="docs-pdiag-stroke-ok" />
            {/* 共通中心から外円・内円への補助半径 */}
            <circle cx="58" cy="50" r="3" class="docs-pdiag-center-ok" />
            <line x1="58" y1="50" x2="34" y2="26" class="docs-pdiag-guide-line" />
            <line x1="58" y1="50" x2="58" y2="16" class="docs-pdiag-guide-line" />
            <line x1="24" y1="50" x2="58" y2="50" class="docs-pdiag-guide-line" />
            <text x="72" y="68" class="docs-pdiag-svg-note is-ok">
              同じ中心を共有し、余白幅 P が全周で均一
            </text>
          </svg>
        </div>
      </div>
    </div>
  )
}

/** 原則 05: 単一の意味 → 3 プラットフォームの命名慣習 */
export function ParityDiagram() {
  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-parity">
        <div class="docs-pdiag-parity-src">
          <span class="docs-pdiag-badge">単一ソース（SSOT）</span>
          <code>{'protocol/themes/*.kdl'}</code>
          <code>{'tokens/**/*.json'}</code>
          <small>意味：ブランド主色（color.brand.primary）</small>
        </div>

        <div class="docs-pdiag-parity-mid" aria-hidden="true">
          <CreoIcon name={SHARED.arrowsClockwise} size={15} />
          <span>Style Dictionary v5</span>
          <span>→</span>
        </div>

        <div class="docs-pdiag-parity-targets">
          <div class="docs-pdiag-target">
            <div class="docs-pdiag-target-top">
              <CreoIcon name={SHARED.browser} size={14} />
              <strong>Web (CSS)</strong>
              <span>kebab-case</span>
            </div>
            <code>--color-brand-primary</code>
          </div>
          <div class="docs-pdiag-target">
            <div class="docs-pdiag-target-top">
              <CreoIcon name={BRAND.swift} size={13} />
              <strong>Apple (SwiftUI)</strong>
              <span>camelCase</span>
            </div>
            <code>.colorBrandPrimary</code>
          </div>
          <div class="docs-pdiag-target">
            <div class="docs-pdiag-target-top">
              <CreoIcon name={BRAND.rust} size={13} />
              <strong>Rust / GPUI</strong>
              <span>SCREAMING_SNAKE</span>
            </div>
            <code>COLOR_BRAND_PRIMARY</code>
          </div>
        </div>
      </div>
    </div>
  )
}

/** 原則 06: トークン参照 vs ハードコード直書きが壊す 3 機能 */
export function NoHardcodeDiagram() {
  const axes = [
    {
      name: '12 テーマ切替',
      ok: 'Light / Dark・全 6 ファミリーへ自動で追従',
      ng: '直書き箇所だけ元の色が残り配色が崩れる',
    },
    {
      name: 'Editor Mode ライブ調整',
      ok: '稼働中の画面上でリアルタイムに値が変化',
      ng: 'スライダーを動かしても直書き箇所が反応しない',
    },
    {
      name: 'Web・Swift・Rust 同期',
      ok: '再ビルド一発で全環境の見た目が一斉に更新',
      ng: '環境ごとに手作業の修正漏れが発生する',
    },
  ] as const

  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-hc-grid">
        <div class="docs-pdiag-hc-col is-ok">
          <div class="docs-pdiag-hc-head">
            <span class="docs-pdiag-status is-ok">OK：トークン経由</span>
            <code>var(--color-brand-primary)</code>
          </div>
          <For each={axes}>
            {(a) => (
              <div class="docs-pdiag-hc-item">
                <strong>{a.name}</strong>
                <span>{a.ok}</span>
              </div>
            )}
          </For>
        </div>

        <div class="docs-pdiag-hc-col is-bad">
          <div class="docs-pdiag-hc-head">
            <span class="docs-pdiag-status is-bad">NG：固定値の直書き</span>
            <code>#61c594 / 16px</code>
          </div>
          <For each={axes}>
            {(a) => (
              <div class="docs-pdiag-hc-item">
                <strong>{a.name}</strong>
                <span>{a.ng}</span>
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  )
}

/** 原則 07: トークン正本・パッケージ実装・ドキュメントの 3 点同期 */
export function LivingDocsDiagram() {
  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-sync">
        <div class="docs-pdiag-sync-nodes">
          <div class="docs-pdiag-sync-node">
            <div class="docs-pdiag-sync-icon">
              <CreoIcon name={SHARED.palette} size={15} />
            </div>
            <strong>1. トークン・テーマ正本</strong>
            <code>{'protocol/*.kdl · tokens/**/*.json · icons/'}</code>
          </div>

          <div class="docs-pdiag-sync-link" aria-hidden="true">
            ⇄
          </div>

          <div class="docs-pdiag-sync-node">
            <div class="docs-pdiag-sync-icon">
              <CreoIcon name={SHARED.wrench} size={15} />
            </div>
            <strong>2. パッケージ実装</strong>
            <code>packages/core · swift · rust · gpui</code>
          </div>

          <div class="docs-pdiag-sync-link" aria-hidden="true">
            ⇄
          </div>

          <div class="docs-pdiag-sync-node">
            <div class="docs-pdiag-sync-icon">
              <CreoIcon name={SHARED.browser} size={15} />
            </div>
            <strong>3. ドキュメント &amp; サイト</strong>
            <code>apps/site · docs/design · README</code>
          </div>
        </div>

        <div class="docs-pdiag-sync-guard">
          <CreoIcon name={SHARED.check} size={14} />
          <span>
            同一 PR で 3 箇所を同時更新し、<code>bun run check:drift</code> と{' '}
            <code>bun run health</code> で乖離を自動検知
          </span>
        </div>
      </div>
    </div>
  )
}

/** 原則 08: 構想主導 × 利用フィードバック駆動の 2 軸ガバナンス */
export function GovernanceDiagram() {
  return (
    <div class="docs-pdiag">
      <div class="docs-pdiag-gov-question">
        判断基準：「利用アプリ側がいまある語彙だけで改善要求を具体的に表現できるか？」
      </div>
      <div class="docs-pdiag-2col">
        <div class="docs-pdiag-panel is-good">
          <div class="docs-pdiag-panel-head">
            <span class="docs-pdiag-badge">まだ語彙がない → 構想主導（creo-ui 主導）</span>
          </div>
          <p class="docs-pdiag-gov-desc">
            新しい概念や基盤ルールを <code>creo-ui</code> 側から先に設計・提案します。
          </p>
          <div class="docs-pdiag-gov-tags">
            <span>5 段階サイズ体系</span>
            <span>5 色 Theme Protocol</span>
            <span>3D Frame 空間遷移</span>
            <span>Editor Mode 4 領域</span>
            <span>アクセシビリティ基準</span>
          </div>
        </div>

        <div class="docs-pdiag-panel">
          <div class="docs-pdiag-panel-head">
            <span class="docs-pdiag-badge is-secondary">
              語彙がある → 現場駆動（利用側フィードバック）
            </span>
          </div>
          <p class="docs-pdiag-gov-desc">
            実際のプロダクト開発で起きた摩擦や要望を起点に API や部品を磨きます。
          </p>
          <div class="docs-pdiag-gov-tags">
            <span>属性・Props の使い勝手</span>
            <span>不足トークンや部品の追加</span>
            <span>テーマ配色の視認性改善</span>
            <span>移行時のつまずき解消</span>
          </div>
        </div>
      </div>
    </div>
  )
}
