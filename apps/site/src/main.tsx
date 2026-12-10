import { render } from '@solidjs/web'
import '@chronista-club/creo-ui/tokens.css'
import '@chronista-club/creo-ui/components.css'
import '@chronista-club/creo-ui/utilities.css'
import './styles/docs.css'
import App from './App'

if (import.meta.env.DEV) {
  import('./dev/agent-bridge')
}

const root = document.getElementById('root')
if (!root) {
  throw new Error('root element not found')
}

render(() => <App />, root)
