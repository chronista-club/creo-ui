import type { LocalizedText } from './types'

type Localized<K extends string> = Record<K, LocalizedText>

/** Built-in localized UI chrome strings for Editor Mode. */
export const messages = {
  editorMode: {
    label: { ja: 'Editor Mode', en: 'Editor Mode' },
    on: { ja: 'ON', en: 'ON' },
    off: { ja: 'OFF', en: 'OFF' },
    clickToSelect: { ja: 'component をクリックで選択', en: 'Click a component to select' },
    selectedPrefix: { ja: '選択中: ', en: 'Selected: ' },
    escapeToExit: { ja: '終了', en: 'exit' },
    escapeToDeselect: { ja: '選択解除', en: 'deselect' },
    toggleShortcut: { ja: 'で切替', en: 'to toggle' },
  } satisfies Localized<
    | 'label'
    | 'on'
    | 'off'
    | 'clickToSelect'
    | 'selectedPrefix'
    | 'escapeToExit'
    | 'escapeToDeselect'
    | 'toggleShortcut'
  >,

  discovery: {
    title: { ja: '画面の部品', en: 'Components on screen' },
    empty: {
      ja: 'creo-ui component が見つかりません。',
      en: 'No creo-ui components found on this page.',
    },
    disabled: {
      ja: '画面の部品の自動検出は無効です。',
      en: 'Automatic component discovery is disabled.',
    },
    pickHint: { ja: '選択してノブを出す', en: 'Select to load its knobs' },
    back: { ja: '戻る', en: 'Back' },
    otherProps: { ja: '他の property…', en: 'Other properties…' },
    otherPropsHint: {
      ja: 'class 全体への上書き (式ごと置換 — density / scale 連動は切れる)',
      en: 'Overrides the whole class (replaces expressions — detaches density / scale)',
    },
    addProperty: { ja: 'property: value で追加', en: 'Add as property: value' },
    copyCss: { ja: 'CSS をコピー', en: 'Copy CSS' },
    copied: { ja: '✓ copied!', en: '✓ copied!' },
    reset: { ja: '戻す', en: 'Reset' },
  } satisfies Localized<
    | 'title'
    | 'empty'
    | 'disabled'
    | 'pickHint'
    | 'back'
    | 'otherProps'
    | 'otherPropsHint'
    | 'addProperty'
    | 'copyCss'
    | 'copied'
    | 'reset'
  >,

  toolPanel: {
    heading: { ja: '▶ ツール', en: '▶ Tools' },
    noFieldsForSelection: {
      ja: 'この選択に紐付く field はありません。',
      en: 'No fields bound to the current selection.',
    },
    noKnobsForComponent: {
      ja: 'この部品にはまだ調整項目がありません。',
      en: 'This component has no adjustments yet.',
    },
    showAllFields: { ja: '全 tool field を表示', en: 'Show all tool fields' },
    scopeInstance: { ja: 'App state', en: 'App state' },
    scopeComponent: { ja: '画面上の component', en: 'On-screen components' },
    scopeToken: { ja: 'Tokens', en: 'Tokens' },
  } satisfies Localized<
    | 'heading'
    | 'noFieldsForSelection'
    | 'noKnobsForComponent'
    | 'showAllFields'
    | 'scopeInstance'
    | 'scopeComponent'
    | 'scopeToken'
  >,
} as const
