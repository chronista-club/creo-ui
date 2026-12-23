-- R-Peek Chains: creo-ui の高速整合チェック（health / docs drift / lint / typecheck）。
return {
  id = "check",
  label = "Check",
  description = "health → check:drift → lint → typecheck を順に実行する",
  slot = "creo-ui-check",
  phases = {
    { id = "health", label = "Health", cmd = { "bun", "run", "health" } },
    { id = "drift", label = "Docs Drift", cmd = { "bun", "run", "check:drift" } },
    { id = "lint", label = "Lint", cmd = { "bun", "run", "lint" } },
    { id = "typecheck", label = "Typecheck", cmd = { "bun", "run", "typecheck" } },
  },
}
