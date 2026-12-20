import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@acloud/plugin-sdk/styles.css'
import { PluginProvider } from '@acloud/plugin-sdk'
import { App } from './App'
import './style.css'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <PluginProvider>
      <App />
    </PluginProvider>
  </StrictMode>,
)
