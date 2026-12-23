import '../generated/registries/brand'
import type { IconName } from '../core/types'

/** Monochrome brand icons (`simple-icons`). */
export const BRAND = {
  github: 'simple-icons:github' as IconName,
  gitlab: 'simple-icons:gitlab' as IconName,
  bitbucket: 'simple-icons:bitbucket' as IconName,
  linear: 'simple-icons:linear' as IconName,
  notion: 'simple-icons:notion' as IconName,
  jira: 'simple-icons:jira' as IconName,
  asana: 'simple-icons:asana' as IconName,
  slack: 'simple-icons:slack' as IconName,
  discord: 'simple-icons:discord' as IconName,
  anthropic: 'simple-icons:anthropic' as IconName,
  openai: 'simple-icons:openai' as IconName,
  googlegemini: 'simple-icons:googlegemini' as IconName,
  vercel: 'simple-icons:vercel' as IconName,
  cloudflare: 'simple-icons:cloudflare' as IconName,
  aws: 'simple-icons:amazonwebservices' as IconName,
  npm: 'simple-icons:npm' as IconName,
  pnpm: 'simple-icons:pnpm' as IconName,
  bun: 'simple-icons:bun' as IconName,
  deno: 'simple-icons:deno' as IconName,
  rust: 'simple-icons:rust' as IconName,
  typescript: 'simple-icons:typescript' as IconName,
  javascript: 'simple-icons:javascript' as IconName,
  python: 'simple-icons:python' as IconName,
  go: 'simple-icons:go' as IconName,
  swift: 'simple-icons:swift' as IconName,
} as const

export type BrandIconKey = keyof typeof BRAND
