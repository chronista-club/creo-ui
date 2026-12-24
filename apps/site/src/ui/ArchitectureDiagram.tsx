import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import { BRAND } from '@chronista-club/creo-ui-icons/registry/brand'
import { createSignal, For } from 'solid-js'
import { A } from './RouterLink'

type LayerId = 'ssot' | 'compiler' | 'targets'

interface LayerSpec {
  id: LayerId
  step: string
  title: string
  summary: string
  links: readonly { label: string; code: string; href: string }[]
}

const LAYERS: readonly LayerSpec[] = [
  {
    id: 'ssot',
    step: 'Layer 1 · Single Source of Truth',
    title: '単一ソース層（KDL · DTCG · SVG）',
    summary: 'すべての色・尺度・拍動・共有アイコンの唯一の正本です。手編集はここだけに行います。',
    links: [
      {
        label: 'Theme Protocol (12 themes)',
        code: 'protocol/themes/*.kdl',
        href: '/foundations/theming',
      },
      {
        label: 'Design Tokens (5-tier)',
        code: 'tokens/**/*.json',
        href: '/foundations/principles',
      },
      { label: 'Shared Icons (70 + 173)', code: 'icons/*.svg', href: '/icons' },
    ],
  },
  {
    id: 'compiler',
    step: 'Layer 2 · Pipeline',
    title: '変換・コード生成層（bun run build）',
    summary:
      'KDL パレットの 53 スロット展開、Style Dictionary v5 変換、アイコン辞書抽出を一括実行します。',
    links: [
      {
        label: 'Multi-platform pipeline',
        code: 'transforms/* · scripts/build-icons.ts',
        href: '/concepts/multi-platform',
      },
    ],
  },
  {
    id: 'targets',
    step: 'Layer 3 · Platforms',
    title: '各プラットフォームの実装パッケージ',
    summary: '生成された定数・テーマ・アイコンを受け取り、各環境の UI 部品と Shell を提供します。',
    links: [
      {
        label: 'Web (SolidJS 2 + CSS)',
        code: 'creo-ui · icons · layout · frame · rhythm · character',
        href: '/getting-started',
      },
      { label: 'Apple (SwiftUI)', code: 'CreoUI (SPM)', href: '/packages/native' },
      {
        label: 'Rust & GPUI 0.3',
        code: 'creo-ui · creo-ui-gpui · creo-inspector',
        href: '/packages/native',
      },
    ],
  },
]

/**
 * creo-ui の 3 層アーキテクチャ（Layer 1: SSOT → Layer 2: 変換 → Layer 3: 各プラットフォーム）を
 * アイソメトリック 3D レイヤー（右上スパイン整列・アイコン入り）と連動インスペクタで表現する図。
 */
export default function ArchitectureDiagram() {
  const [active, setActive] = createSignal<LayerId | null>(null)

  const stateOf = (id: LayerId) => {
    const cur = active()
    if (!cur) return 'idle'
    return cur === id ? 'focus' : 'dim'
  }

  return (
    <div class="docs-arch3d" onPointerLeave={() => setActive(null)}>
      {/* 左: 3D アイソメトリック積層ステージ（L1 → L2 → L3） */}
      <div class="docs-arch3d-stage" aria-hidden="true">
        <div class="docs-arch3d-glow" />
        <div class="docs-arch3d-scene">
          {/* カードタイトル行中央 (x=306, top+24) からタイトル行の 3D 軸 (+X_card: Δx=+46, Δy=-13.7) に沿って伸ばすバス線 */}
          <svg class="docs-arch3d-bus" viewBox="0 0 364 436" fill="none">
            <title>3D layer axis bus</title>
            {/* 3D Z軸（積層方向の垂直バス x=352: カード最右端 x≈343 のすぐ外側） */}
            <path d="M352 32.3 V280.3" class="docs-arch3d-bus-spine" />
            {/* L1 -> L2 -> L3 下向きフロー矢印 */}
            <path d="M348.8 92 L352 97.5 L355.2 92" class="docs-arch3d-bus-arrow" />
            <path d="M348.8 216 L352 221.5 L355.2 216" class="docs-arch3d-bus-arrow" />

            {/* 各カードのタイトル行中央右端 (306, top+24) からカードタイトル軸と同一角度で伸びる 3D リーダー */}
            <g class="docs-arch3d-bus-leg" data-state={stateOf('ssot')}>
              <path d="M306 46 L352 32.3" />
              <circle cx="306" cy="46" r="3.2" class="docs-arch3d-dot" />
              <circle cx="352" cy="32.3" r="2.4" class="docs-arch3d-joint" />
            </g>
            <g class="docs-arch3d-bus-leg" data-state={stateOf('compiler')}>
              <path d="M306 170 L352 156.3" />
              <circle cx="306" cy="170" r="3.2" class="docs-arch3d-dot" />
              <circle cx="352" cy="156.3" r="2.4" class="docs-arch3d-joint" />
            </g>
            <g class="docs-arch3d-bus-leg" data-state={stateOf('targets')}>
              <path d="M306 294 L352 280.3" />
              <circle cx="306" cy="294" r="3.2" class="docs-arch3d-dot" />
              <circle cx="352" cy="280.3" r="2.4" class="docs-arch3d-joint" />
            </g>
          </svg>

          {/* Layer 1 (Top): SSOT */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--l1"
            data-state={stateOf('ssot')}
            onPointerEnter={() => setActive('ssot')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill is-ssot">L1 · SSOT</span>
              <span>SINGLE SOURCE OF TRUTH</span>
            </div>
            <div class="docs-arch3d-tiles">
              <div class="docs-arch3d-tile is-ssot">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={SHARED.palette} size={14} />
                  <strong>KDL</strong>
                </div>
                <span>12 Themes</span>
              </div>
              <div class="docs-arch3d-tile is-ssot">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={SHARED.sliders} size={14} />
                  <strong>DTCG</strong>
                </div>
                <span>5-Tier Tokens</span>
              </div>
              <div class="docs-arch3d-tile is-ssot">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={SHARED.sparkles} size={14} />
                  <strong>SVG</strong>
                </div>
                <span>70 + 173 Icons</span>
              </div>
            </div>
          </div>

          {/* Layer 2 (Middle): Compiler */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--l2"
            data-state={stateOf('compiler')}
            onPointerEnter={() => setActive('compiler')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill">L2</span>
              <CreoIcon name={SHARED.gearSix} size={13} />
              <span>COMPILER · bun run build</span>
            </div>
            <div class="docs-arch3d-chips">
              <span>
                <CreoIcon name={SHARED.arrowsClockwise} size={12} />
                Protocol
              </span>
              <span>
                <CreoIcon name={SHARED.treeStructure} size={12} />
                Style Dictionary v5
              </span>
              <span>
                <CreoIcon name={SHARED.wrench} size={12} />
                Icon Builder
              </span>
            </div>
          </div>

          {/* Layer 3 (Bottom): Platforms */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--l3"
            data-state={stateOf('targets')}
            onPointerEnter={() => setActive('targets')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill">L3</span>
              <span>PLATFORMS &amp; PACKAGES</span>
            </div>
            <div class="docs-arch3d-tiles">
              <div class="docs-arch3d-tile">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={SHARED.browser} size={14} />
                  <strong>Web</strong>
                </div>
                <span>Solid 2 · CSS</span>
              </div>
              <div class="docs-arch3d-tile">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={BRAND.swift} size={13} />
                  <strong>Apple</strong>
                </div>
                <span>SwiftUI</span>
              </div>
              <div class="docs-arch3d-tile">
                <div class="docs-arch3d-tile-top">
                  <CreoIcon name={BRAND.rust} size={13} />
                  <strong>Rust</strong>
                </div>
                <span>Tokens · GPUI</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* 右: Layer 1 → 2 → 3 順の説明リスト（3D レイヤーと双方向連動） */}
      <div class="docs-arch3d-legend">
        <For each={LAYERS}>
          {(layer) => (
            <div
              class="docs-arch3d-card"
              data-state={stateOf(layer.id)}
              onPointerEnter={() => setActive(layer.id)}
              onFocusIn={() => setActive(layer.id)}
            >
              <div class="docs-arch3d-card-step">{layer.step}</div>
              <h3 class="docs-arch3d-card-title">{layer.title}</h3>
              <p class="docs-arch3d-card-body">{layer.summary}</p>
              <div class="docs-arch3d-links">
                <For each={layer.links}>
                  {(lnk) => (
                    <A href={lnk.href} class="docs-arch3d-link">
                      <span class="docs-arch3d-link-label">{lnk.label}</span>
                      <span class="docs-arch3d-link-code">{lnk.code}</span>
                    </A>
                  )}
                </For>
              </div>
            </div>
          )}
        </For>
      </div>
    </div>
  )
}
