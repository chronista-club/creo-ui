-- R-Peek Chains: creo-ui demo サイトを停止する。
return {
  id = "demo:down",
  label = "Demo Down",
  description = "管理中の apps/site dev server (http://127.0.0.1:13600/creo-ui/) を停止する",
  slot = "demo-site",
  phases = {
    { id = "down", label = "Stop", cmd = { "bash", "scripts/chains/demo-ctl.sh", "down" } },
  },
}
