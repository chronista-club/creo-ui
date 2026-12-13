# 02. 配布パッケージの単独導入検査

> **Status**: Active
> **Related**: `mem_1Cf1aYkR2EcfhbdmQxpVSx`（R02）, `mem_1Chs28dbjhtgV3epSSz7FN`
> **対象**: `scripts/check-package-install.mjs`, `package.json`, `.github/workflows/ci.yml`

## 配布検査

```sh
bun install --frozen-lockfile
bun run build
bun run build:packages
bun run test:packages
```

`scripts/check-package-install.mjs` は公開対象の各 package を `npm pack --ignore-scripts` し、
tarball 内の全 exports のファイル存在を調べる。ビルド不足を pack 時の自動生成で隠さない。
新しい一時ディレクトリでその tarball を npm install し、公開 JS / 型 / CSS を import する
最小 app を typecheck / Vite build する。repo の source alias や sibling は使わない。
次に同じ package-lock.json を別の空ディレクトリに渡して npm ci / typecheck / build し、
lockfile が変化していないことを検査する。成功・失敗時とも一時ディレクトリをログに残す。

root の Bun lockfile は CI の frozen install で検査する。consumer の npm lockfile は
tarball の整合性と再導入を検査するもので、将来の全ての依存更新を固定するものではない。
公開済み npm バージョンの検査、実ブラウザの視覚・アクセシビリティ検査とは区別する。

## Status log

- 2026-09-14: R02 で tarball 単独導入検査（`scripts/check-package-install.mjs`）と sibling checkout 不要化を導入。
- 2026-12-10: アスリート体型化（`mem_1Chs28dbjhtgV3epSSz7FN`）で `packages/md-view` を撤去（再設計時はゼロから構築）し、残る公開対象 Web パッケージ群の配布契約文書へ整理。さらに配布 `dist/*.css` のビルド時コメント除去と npm tarball からの `.map` 除外（`sourcemap: false` / `declarationMap: false` / `files` 除外指定）を適用。
