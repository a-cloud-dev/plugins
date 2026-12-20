import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@acloud/plugin-sdk/styles.css'
import 'katex/dist/katex.min.css'
import './style.css'
import { PluginProvider } from '@acloud/plugin-sdk'
import { App } from './App'

createRoot(document.getElementById('root')!).render(
  <StrictMode><PluginProvider><App /></PluginProvider></StrictMode>,
)
