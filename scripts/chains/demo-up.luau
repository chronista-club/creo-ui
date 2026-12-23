-- R-Peek Chains: creo-ui 公式ドキュメント / demo サイト (apps/site @ :13600) を起動して疎通確認する。
return {
  id = "demo:up",
  label = "Demo Up",
  description = "apps/site dev server (http://127.0.0.1:13600/creo-ui/) をバックグラウンド起動して疎通確認する（ワンショット）",
  slot = "demo-site",
  phases = {
    { id = "up", label = "Start & Probe", cmd = { "bash", "scripts/chains/demo-ctl.sh", "up" } },
  },
}
