import { CreoIcon, SHARED } from '@chronista-club/creo-ui-icons'
import type { JSX } from '@solidjs/web'
import { createMemo, createSignal, For, onCleanup } from 'solid-js'
import { tokenizeCode } from './tokenize-code'

export interface CodeBlockProps {
  code: string
  style?: JSX.CSSProperties
  class?: string
  copyable?: boolean
}

/**
 * creo-ui の 12 テーマ（Light / Dark）に連動してシンタックスカラーが切り替わるコードブロック。
 */
export function CodeBlock(props: CodeBlockProps) {
  const [copied, setCopied] = createSignal(false)
  let timer: ReturnType<typeof setTimeout> | undefined

  onCleanup(() => {
    if (timer) clearTimeout(timer)
  })

  const tokens = createMemo(() => tokenizeCode(props.code))

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(props.code)
      setCopied(true)
      if (timer) clearTimeout(timer)
      timer = setTimeout(() => setCopied(false), 1600)
    } catch {
      // clipboard unavailable
    }
  }

  return (
    <div class={`docs-code-wrap${props.class ? ` ${props.class}` : ''}`} style={props.style}>
      {props.copyable !== false && (
        <button
          type="button"
          class="docs-code-copy"
          data-copied={copied() ? 'true' : undefined}
          aria-label={copied() ? 'コピーしました' : 'コードをコピー'}
          title={copied() ? 'Copied' : 'Copy code'}
          onClick={handleCopy}
        >
          <CreoIcon name={copied() ? SHARED.check : SHARED.copy} size={14} />
        </button>
      )}
      <pre class="docs-code">
        <code>
          <For each={tokens()}>
            {(tok) =>
              tok.kind === 'plain' ? (
                tok.text
              ) : (
                <span class={`docs-syn-${tok.kind}`}>{tok.text}</span>
              )
            }
          </For>
        </code>
      </pre>
    </div>
  )
}

export default CodeBlock
