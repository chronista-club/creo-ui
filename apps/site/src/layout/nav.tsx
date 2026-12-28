import type { RailDef } from '@chronista-club/creo-ui/shells'
import { CreoIcon, type IconName, SHARED } from '@chronista-club/creo-ui-icons'
import type { Component } from 'solid-js'

export interface NavItem {
  href: string
  label: string
  tag?: string
}

export interface NavGroup {
  title: string
  items: readonly NavItem[]
}

export type RailSectionId = 'start' | 'foundations' | 'components' | 'packages'

export interface RailSection {
  id: RailSectionId
  label: string
  /** CURail の照合ルート（prefix 衝突を避けるためセクション専用の仮想ルートを使う） */
  railRoute: string
  /** レールクリック時の遷移先 */
  defaultHref: string
  iconName: IconName
  order: number
  groups: readonly NavGroup[]
}

export const NAV_SECTIONS: readonly RailSection[] = [
  {
    id: 'start',
    label: 'Start',
    railRoute: '/__start',
    defaultHref: '/',
    iconName: SHARED.compass,
    order: 0,
    groups: [
      {
        title: 'Start',
        items: [
          { href: '/', label: 'Home' },
          { href: '/ecosystem', label: 'Ecosystem map', tag: '12 pkg' },
          { href: '/getting-started', label: 'Getting started' },
        ],
      },
      {
        title: 'Quick jumps',
        items: [
          { href: '/packages/shells', label: 'App Layout（枠組み）' },
          { href: '/components', label: 'All components' },
          { href: '/packages/rhythm', label: 'Rhythm & Presence', tag: 'live' },
          { href: '/packages/character', label: 'Creo Character', tag: 'live' },
          { href: '/icons', label: 'Icons (70 shared)' },
        ],
      },
    ],
  },
  {
    id: 'foundations',
    label: 'Foundations',
    railRoute: '/__foundations',
    defaultHref: '/foundations/principles',
    iconName: SHARED.palette,
    order: 1,
    groups: [
      {
        title: 'Foundations',
        items: [
          { href: '/foundations/principles', label: 'Principles' },
          { href: '/foundations/color', label: 'Color & Protocol' },
          { href: '/foundations/theming', label: 'Theming' },
          { href: '/foundations/typography', label: 'Typography' },
          { href: '/foundations/spacing', label: 'Spacing & Margin' },
          { href: '/foundations/radius', label: 'Radius' },
          { href: '/foundations/concentric-corner', label: 'Concentric corner', tag: 'HIG' },
          { href: '/foundations/shadow', label: 'Shadow' },
          { href: '/foundations/density', label: 'Density mode' },
          { href: '/foundations/focus-ring', label: 'Focus Ring', tag: 'a11y' },
          { href: '/foundations/motion', label: 'Motion', tag: 'rubric' },
          { href: '/foundations/iconography', label: 'Iconography' },
          { href: '/foundations/kinetic-typography', label: 'Kinetic typography', tag: 'opt-in' },
        ],
      },
      {
        title: 'Cross-platform',
        items: [{ href: '/concepts/multi-platform', label: 'Multi-platform pipeline' }],
      },
    ],
  },
  {
    id: 'components',
    label: 'Components',
    railRoute: '/__components',
    defaultHref: '/components',
    iconName: SHARED.list,
    order: 2,
    groups: [
      {
        title: 'Catalog',
        items: [
          { href: '/components', label: 'All components' },
          { href: '/icons', label: 'Icons', tag: '70' },
        ],
      },
      {
        title: 'Layout',
        items: [
          { href: '/packages/shells', label: 'App Layout（外枠・レール）', tag: 'live' },
          { href: '/components/stack', label: 'Stack' },
          { href: '/components/grid', label: 'Grid' },
          { href: '/components/container', label: 'Container' },
          { href: '/components/divider', label: 'Divider' },
        ],
      },
      {
        title: 'Form & Input',
        items: [
          { href: '/components/button', label: 'Button' },
          { href: '/components/input', label: 'Input' },
          { href: '/components/select', label: 'Select' },
          { href: '/components/combobox', label: 'Combobox' },
          { href: '/components/checkbox', label: 'Checkbox' },
          { href: '/components/radio', label: 'Radio' },
          { href: '/components/switch', label: 'Switch' },
          { href: '/components/segmented', label: 'Segmented' },
          { href: '/components/form-field', label: 'Form field' },
        ],
      },
      {
        title: 'Data & Display',
        items: [
          { href: '/components/card', label: 'Card' },
          { href: '/components/avatar', label: 'Avatar' },
          { href: '/components/badge', label: 'Badge' },
          { href: '/components/table', label: 'Table' },
          { href: '/components/timeline', label: 'Timeline' },
          { href: '/components/accordion', label: 'Accordion' },
          { href: '/components/empty-state', label: 'Empty state' },
        ],
      },
      {
        title: 'Navigation',
        items: [
          { href: '/components/header', label: 'Header' },
          { href: '/components/pill-group', label: 'Pill group', tag: 'new' },
          { href: '/components/tabs', label: 'Tabs' },
          { href: '/components/breadcrumbs', label: 'Breadcrumbs' },
          { href: '/components/pagination', label: 'Pagination' },
          { href: '/components/stepper', label: 'Stepper' },
        ],
      },
      {
        title: 'Feedback',
        items: [
          { href: '/components/alert', label: 'Alert' },
          { href: '/components/toast', label: 'Toast' },
          { href: '/components/progress', label: 'Progress' },
          { href: '/components/skeleton', label: 'Skeleton' },
          { href: '/components/error-boundary', label: 'Error boundary' },
        ],
      },
      {
        title: 'Overlay',
        items: [
          { href: '/components/dialog', label: 'Dialog' },
          { href: '/components/drawer', label: 'Drawer' },
          { href: '/components/popover', label: 'Popover' },
          { href: '/components/menu', label: 'Menu' },
          { href: '/components/tooltip', label: 'Tooltip' },
        ],
      },
    ],
  },
  {
    id: 'packages',
    label: 'Packages',
    railRoute: '/__packages',
    defaultHref: '/packages',
    iconName: SHARED.treeStructure,
    order: 3,
    groups: [
      {
        title: 'Overview',
        items: [{ href: '/packages', label: 'Packages overview', tag: '12 pkg' }],
      },
      {
        title: 'Editor Mode（ライブ編集）',
        items: [
          { href: '/concepts/editor-mode', label: 'コンセプト・プロトコル' },
          { href: '/concepts/layers', label: 'Layers（非侵襲分離）' },
          { href: '/lab/editor', label: '試す: Editor surface', tag: 'live' },
        ],
      },
      {
        title: 'Motion & Rhythm',
        items: [
          { href: '/packages/rhythm', label: 'Rhythm & Presence', tag: 'live' },
          { href: '/concepts/frame-system', label: 'Frame system（設計）' },
          { href: '/lab/frame', label: '試す: Frame & Gaze', tag: 'spec' },
          { href: '/lab/frame-nest', label: '試す: Frame in Frame', tag: 'spike' },
        ],
      },
      {
        title: 'Pane Layout & Character',
        items: [
          { href: '/lab/layout', label: 'Layout Engine（2D 分割）', tag: 'live' },
          { href: '/packages/character', label: 'Creo Character', tag: 'live' },
          { href: '/lab/character', label: '試す: Character editor', tag: 'live' },
        ],
      },
      {
        title: 'Input & Native',
        items: [
          { href: '/lab/vision', label: 'Vision input（カメラ）', tag: 'live' },
          { href: '/packages/native', label: 'Apple · Rust · GPUI' },
        ],
      },
    ],
  },
] as const

/** `/creo-ui/components/button` → `/components/button` に正規化する */
export function normalizeSitePath(rawPathname: string): string {
  const withoutBase =
    rawPathname === '/creo-ui' || rawPathname === '/creo-ui/'
      ? '/'
      : rawPathname.startsWith('/creo-ui/')
        ? rawPathname.slice('/creo-ui'.length)
        : rawPathname
  return withoutBase || '/'
}

/** 現在の URL から対応する Rail セクションを判定する */
export function sectionForPath(rawPathname: string): RailSection {
  const path = normalizeSitePath(rawPathname)
  if (path.startsWith('/foundations') || path === '/concepts/multi-platform') {
    return NAV_SECTIONS[1]
  }
  if (path.startsWith('/components') || path.startsWith('/icons') || path === '/packages/shells') {
    return NAV_SECTIONS[2]
  }
  if (
    path.startsWith('/packages') ||
    path.startsWith('/concepts') ||
    path === '/editor-mode' ||
    path.startsWith('/lab') ||
    path.startsWith('/playground')
  ) {
    return NAV_SECTIONS[3]
  }
  return NAV_SECTIONS[0]
}

/** 現在の URL からヘッダ用の静かな現在地 `{ section, page }` を返す */
export function breadcrumbForPath(rawPathname: string): {
  section: RailSection
  page?: string
} {
  const path = normalizeSitePath(rawPathname)
  const section = sectionForPath(rawPathname)
  if (path === '/') return { section }
  for (const group of section.groups) {
    const exact = group.items.find((item) => item.href === path)
    if (exact) return { section, page: exact.label }
  }
  return { section }
}

/** `CURail` に渡す仮想 pathname を返す（`selectRailId` の最長一致を常に 1 セクションに確定させる） */
export function railPathnameFor(rawPathname: string): string {
  return sectionForPath(rawPathname).railRoute
}

export function buildRailRegistry(renderPeek: (section: RailSection) => Component): RailDef[] {
  return NAV_SECTIONS.map((section) => ({
    id: section.id,
    labelKey: section.label,
    route: section.railRoute,
    order: section.order,
    icon: () => <CreoIcon name={section.iconName} size={20} />,
    peek: renderPeek(section),
  }))
}
