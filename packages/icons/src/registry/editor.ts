import '../generated/registries/editor'
import type { IconName } from '../core/types'

/** Editor, layout, and Git icons (`codicon`). */
export const EDITOR = {
  terminal: 'codicon:terminal' as IconName,
  terminalBash: 'codicon:terminal-bash' as IconName,
  terminalNew: 'codicon:terminal-cmd' as IconName,
  splitHorizontal: 'codicon:split-horizontal' as IconName,
  splitVertical: 'codicon:split-vertical' as IconName,
  sidebarLeft: 'codicon:layout-sidebar-left' as IconName,
  sidebarRight: 'codicon:layout-sidebar-right' as IconName,
  panelBottom: 'codicon:layout-panel' as IconName,
  layout: 'codicon:layout' as IconName,
  gitBranch: 'codicon:git-branch' as IconName,
  gitMerge: 'codicon:git-merge' as IconName,
  gitPullRequest: 'codicon:git-pull-request' as IconName,
  gitCommit: 'codicon:git-commit' as IconName,
  gitCompare: 'codicon:git-compare' as IconName,
  sourceControl: 'codicon:source-control' as IconName,
  fold: 'codicon:fold' as IconName,
  unfold: 'codicon:unfold' as IconName,
  findReplace: 'codicon:replace' as IconName,
  references: 'codicon:references' as IconName,
  notebook: 'codicon:notebook' as IconName,
  debug: 'codicon:debug' as IconName,
  extensions: 'codicon:extensions' as IconName,
  output: 'codicon:output' as IconName,
} as const

export type EditorIconKey = keyof typeof EDITOR
