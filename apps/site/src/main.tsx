import { render } from '@solidjs/web'
import '@chronista-club/creo-ui/tokens.css'
import '@chronista-club/creo-ui/components.css'
import '@chronista-club/creo-ui/utilities.css'
import '@chronista-club/creo-ui/shells/index.css'
import '@chronista-club/creo-character/styles.css'
import './styles/docs.css'
import App from './App'

const root = document.getElementById('root')
if (!root) {
  throw new Error('root element not found')
}

render(() => <App />, root)
