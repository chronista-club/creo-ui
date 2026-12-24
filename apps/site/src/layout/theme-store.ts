import { createEffect, createMemo, createSignal } from 'solid-js'

export type FamilyId = 'mint' | 'sora' | 'contrast' | 'oldschool' | 'tale' | 'ichimi'
export type Mode = 'light' | 'dark'
export type ThemeId = `${FamilyId}-${Mode}`

export interface FamilyMeta {
  id: FamilyId
  label: string
  isDefault?: boolean
  /** 5 色カラフル版パレット */
  palette: readonly [string, string, string, string, string]
  /** 閉じたトリガーピル用の代表 2 色 */
  miniDots: readonly [string, string]
  /** KDL 上の役割割り当て概要 */
  rolesSummary: string
  /** 配色構成の特徴 */
  hueSummary: string
  /** 雰囲気・トーン */
  mood: string
  /** 向いている画面・用途 */
  useCase: string
}

export const THEME_FAMILIES: readonly FamilyMeta[] = [
  {
    id: 'mint',
    label: 'Creo',
    isDefault: true,
    palette: [
      'oklch(0.78 0.13 140)',
      'oklch(0.75 0.12 160)',
      'oklch(0.75 0.11 195)',
      'oklch(0.72 0.11 250)',
      'oklch(0.7 0.12 300)',
    ],
    miniDots: ['oklch(0.75 0.12 160)', 'oklch(0.7 0.12 300)'],
    rolesSummary: 'canvas=c1 · ink=c2 · primary=c3 · secondary=c4 · tertiary=c5',
    hueSummary: 'ミントグリーン（160°）× バイオレット（300°）× シアン（195°）',
    mood: '萌芽・静寂・持続する集中',
    useCase: 'エコシステム全体の標準テーマ。日常の開発・思考・キャンバス作業全般',
  },
  {
    id: 'sora',
    label: 'Sora',
    palette: [
      'oklch(0.851 0.112 155.1)',
      'oklch(0.918 0.104 172.7)',
      'oklch(0.958 0.054 196.3)',
      'oklch(0.943 0.086 149.8)',
      'oklch(0.98 0.073 107.7)',
    ],
    miniDots: ['oklch(0.851 0.112 155.1)', 'oklch(0.958 0.054 196.3)'],
    rolesSummary: 'canvas=c3 · ink=c1 · primary=c1 · secondary=c2 · tertiary=c5',
    hueSummary: 'アクアミント（155°〜173°）× ペールスカイ（196°）× ライムイエロー（108°）',
    mood: '澄んだ空気感・透明感・軽やかさ',
    useCase: 'ダッシュボード・監視画面・長時間開いておくワークスペース',
  },
  {
    id: 'contrast',
    label: 'Contrast',
    palette: [
      'oklch(0.505 0.15 270.7)',
      'oklch(0.27 0.149 270.6)',
      'oklch(0.726 0.205 333.7)',
      'oklch(0.648 0.271 346.5)',
      'oklch(0.88 0.102 200.1)',
    ],
    miniDots: ['oklch(0.505 0.15 270.7)', 'oklch(0.648 0.271 346.5)'],
    rolesSummary: 'canvas=c1 · ink=c2 · primary=c3 · secondary=c4 · tertiary=c5',
    hueSummary: 'ディープバイオレット（270°）× マゼンタピンク（334°〜346°）× シアン（200°）',
    mood: '高揚感・演出・強いコントラスト',
    useCase: 'クリエイティブ制作・プレゼン・デモ画面・ヒーロー演出',
  },
  {
    id: 'oldschool',
    label: 'Old School',
    palette: [
      'oklch(0.658 0.119 218.5)',
      'oklch(0.732 0.14 111.3)',
      'oklch(0.98 0.099 109.9)',
      'oklch(0.393 0.106 141.7)',
      'oklch(0.706 0.187 47.2)',
    ],
    miniDots: ['oklch(0.658 0.119 218.5)', 'oklch(0.706 0.187 47.2)'],
    rolesSummary: 'canvas=c1 · ink=c2 · primary=c3 · secondary=c4 · tertiary=c5',
    hueSummary: 'オリーブ＆フォレスト（111°〜142°）× クリーム紙色 × アンバーオレンジ（47°）',
    mood: '紙とインクの落ち着き・レトロ・タイポグラフィ重視',
    useCase: 'ドキュメント閲覧・長文リーディング・ブログ・落ち着いた業務画面',
  },
  {
    id: 'tale',
    label: 'Tale',
    palette: [
      'oklch(0.377 0.036 233.8)',
      'oklch(0.635 0.076 183.1)',
      'oklch(0.833 0.106 90.9)',
      'oklch(0.775 0.109 62.8)',
      'oklch(0.67 0.129 39.1)',
    ],
    miniDots: ['oklch(0.635 0.076 183.1)', 'oklch(0.67 0.129 39.1)'],
    rolesSummary: 'canvas=c1 · ink=c3 · primary=c2 · secondary=c5 · tertiary=c4',
    hueSummary: 'スレートネイビー（234°）× ティール（183°）× マスタード（91°）× テラコッタ（39°）',
    mood: '物語の温もり・絵本のような親しみやすさ',
    useCase: 'ストーリーテリング・ノート・キャラクターや世界観を伴う画面',
  },
  {
    id: 'ichimi',
    label: 'Ichimi',
    palette: [
      'oklch(0.482 0.092 308.4)',
      'oklch(0.263 0.098 311.9)',
      'oklch(0.684 0.192 351.5)',
      'oklch(0.603 0.24 6.4)',
      'oklch(0.768 0.028 208.3)',
    ],
    miniDots: ['oklch(0.684 0.192 351.5)', 'oklch(0.603 0.24 6.4)'],
    rolesSummary: 'canvas=c2 · ink=c5 · primary=c3 · secondary=c4 · tertiary=c1',
    hueSummary:
      'ディーププラム（312°）× ローズピンク（351°）× クリムゾン（6°）× セージミスト（208°）',
    mood: '芯のある重低音・艶やかさ・ライブステージ感',
    useCase: '配信・音楽・クリエイティブ制作ツール・個性際立つブランド画面',
  },
]

const VALID_IDS = new Set<string>(THEME_FAMILIES.flatMap((f) => [`${f.id}-light`, `${f.id}-dark`]))
const STORAGE_KEY = 'creo-ui-docs.theme'

function readInitialTheme(): ThemeId {
  if (typeof window !== 'undefined') {
    try {
      const saved = window.localStorage.getItem(STORAGE_KEY)
      if (saved && VALID_IDS.has(saved)) return saved as ThemeId
    } catch {}
  }
  return 'mint-dark'
}

export function splitTheme(id: ThemeId): { family: FamilyId; mode: Mode } {
  const [family, mode] = id.split('-') as [FamilyId, Mode]
  return { family, mode }
}

const [activeTheme, setActiveThemeSignal] = createSignal<ThemeId>(readInitialTheme())

function persistAndApply(next: ThemeId) {
  if (typeof document !== 'undefined') {
    document.documentElement.setAttribute('data-theme', next)
  }
  if (typeof window !== 'undefined') {
    try {
      window.localStorage.setItem(STORAGE_KEY, next)
    } catch {}
  }
}

export function useDocsTheme() {
  const current = createMemo(() => splitTheme(activeTheme()))
  const currentFamily = createMemo(
    () => THEME_FAMILIES.find((f) => f.id === current().family) ?? THEME_FAMILIES[0],
  )

  createEffect(
    () => activeTheme(),
    (next) => {
      persistAndApply(next)
    },
  )

  const setTheme = (next: ThemeId) => {
    setActiveThemeSignal(next)
    persistAndApply(next)
  }

  return {
    theme: activeTheme,
    setTheme,
    current,
    currentFamily,
  }
}
