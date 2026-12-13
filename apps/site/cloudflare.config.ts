// anycreative-doc hub worker から service binding で転送される assets-only worker (独自 route なし)。
// dist は site:build で事前生成し、cf deploy はビルドを走らせない。
import { defineConfig } from 'cf/config'

export default defineConfig({
  worker: {
    name: 'creo-ui-doc',
    compatibilityDate: '2026-07-01',
    assets: {
      notFoundHandling: 'single-page-application',
    },
  },
})
