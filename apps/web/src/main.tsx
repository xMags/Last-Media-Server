import '@fontsource/inter/400.css'
import '@fontsource/inter/500.css'
import '@fontsource/inter/600.css'
import './styles.css'
import './styles/base.css'
import './styles/controls.css'
import './styles/shell.css'
import './styles/browse.css'
import './styles/titles.css'
import './styles/naming.css'
import './styles/panels.css'
import './styles/server.css'
import './styles/entry.css'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './app/App'
import { startRouter } from './app/router'
import { startTheme } from './state/theme'

startTheme()
startRouter()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
