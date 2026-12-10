interface AgentOp {
  op: string
  args?: unknown[]
}

function applyOp(op: AgentOp) {
  const editor = (window as unknown as { creoEditor?: Record<string, unknown> }).creoEditor
  if (!editor) {
    console.warn(
      '[creo:agent] window.creoEditor が未マウントです。Playground か Component ページを開いてください。',
      op,
    )
    return
  }
  const fn = editor[op.op]
  if (typeof fn !== 'function') {
    console.warn(`[creo:agent] creoEditor.${op.op} は呼び出せません`, op)
    return
  }
  try {
    const result = (fn as (...a: unknown[]) => unknown).apply(editor, op.args ?? [])
    console.log(`[creo:agent] ✓ creoEditor.${op.op}`, op.args ?? [], '→', result)
  } catch (err) {
    console.error(`[creo:agent] creoEditor.${op.op} が失敗しました:`, err)
  }
}

interface AgentSet {
  var: string
  value: string
  persisted?: { file: string } | null
}

function applySet(msg: AgentSet) {
  document.documentElement.style.setProperty(msg.var, msg.value)
  const tail = msg.persisted ? ` → 永続化 ${msg.persisted.file}` : ' (live のみ)'
  console.log(`[creo:agent] ✓ set ${msg.var} = ${msg.value}${tail}`)
}

if (import.meta.hot) {
  import.meta.hot.on('creo:agent', applyOp)
  import.meta.hot.on('creo:agent:set', applySet)
  console.info('[creo:agent] bridge ready — 手元 Claude からの op を待機中です')
}
