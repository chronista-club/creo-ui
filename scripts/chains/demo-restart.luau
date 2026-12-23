-- R-Peek Chains: creo-ui demo サイトを再起動する。
return {
  id = "demo:restart",
  label = "Demo Restart",
  description = "apps/site dev server (http://127.0.0.1:13600/creo-ui/) を停止→起動して疎通確認する",
  slot = "demo-site",
  phases = {
    { id = "down", label = "Stop", cmd = { "bash", "scripts/chains/demo-ctl.sh", "down" } },
    { id = "up", label = "Start & Probe", cmd = { "bash", "scripts/chains/demo-ctl.sh", "up" } },
  },
}
