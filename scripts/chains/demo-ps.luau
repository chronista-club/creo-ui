-- R-Peek Chains: creo-ui demo サイトの稼働状態を確認する。
return {
  id = "demo:ps",
  label = "Demo Status",
  description = "apps/site dev server (http://127.0.0.1:13600/creo-ui/) の稼働状態・PID・ログパスを表示する",
  slot = "demo-site",
  phases = {
    { id = "ps", label = "Status", cmd = { "bash", "scripts/chains/demo-ctl.sh", "ps" } },
  },
}
