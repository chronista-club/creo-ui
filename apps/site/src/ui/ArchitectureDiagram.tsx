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
          {/* カード面に一切被らない右上コーナー引き出し線 + 外側垂直バス */}
          <svg class="docs-arch3d-bus" viewBox="0 0 364 424" fill="none">
            <title>Layer flow bus</title>
            {/* L1 / L2 / L3 右上角 (304, y) から外側バス (352, y) への水平リーダー */}
            <path d="M304 18 H352" stroke="currentColor" stroke-width="1.5" />
            <path d="M304 142 H352" stroke="currentColor" stroke-width="1.5" />
            <path d="M304 266 H352" stroke="currentColor" stroke-width="1.5" />
            {/* カード右外側の垂直バス (x=352: カード最右端 x≈343 のさらに外側) */}
            <path d="M352 18 V266" stroke="currentColor" stroke-width="1.5" />
            {/* L1 -> L2 -> L3 の下向きフロー矢印 */}
            <path
              d="M348.5 82 L352 87 L355.5 82"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
            <path
              d="M348.5 206 L352 211 L355.5 206"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
            {/* 各カード右上角のアンカードット */}
            <circle cx="304" cy="18" r="3.5" class="docs-arch3d-dot" />
            <circle cx="304" cy="142" r="3.5" class="docs-arch3d-dot" />
            <circle cx="304" cy="266" r="3.5" class="docs-arch3d-dot" />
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
