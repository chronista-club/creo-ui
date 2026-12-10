import solid from '@solidjs/vite-plugin'
import basicSsl from '@vitejs/plugin-basic-ssl'
import { defineConfig } from 'vite'
import { creoAgentBridge } from './vite-plugins/creo-agent-bridge'

// visionOS / iOS Safari の LAN IP 越し getUserMedia() には HTTPS が必須。
// Chrome 自動操作は自己署名 interstitial で止まるため CREO_SITE_HTTP=1 で HTTP に戻せる。
const useHttps = process.env.CREO_SITE_HTTP !== '1'

export default defineConfig({
  // doc.anycreative.tech hub 配下 /creo-ui/ の公開パスと asset URL を一致させる
  base: '/creo-ui/',
  plugins: useHttps ? [solid(), basicSsl(), creoAgentBridge()] : [solid(), creoAgentBridge()],
  server: {
    host: true,
    // Caddy dev passthrough (upstream 13600 固定) と他帯域保護のため strictPort で固定
    port: 13600,
    strictPort: true,
    // container Caddy からの dev passthrough 時に DNS rebinding 防御の 403 を防ぐ
    allowedHosts: ['.creo-ui', 'creo-ui.demo', 'host.containers.internal'],
  },
})
