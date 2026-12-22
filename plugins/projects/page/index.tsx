import { definePlugin } from '@a-cloud/ui'
import { Directory } from './directory.tsx'
import { main as de } from './messages/de.ts'
import { tools as deTools } from './messages/deTools.ts'
import { main as en } from './messages/en.ts'
import { tools as enTools } from './messages/enTools.ts'

definePlugin({
  views: { Directory },
  messages: { en: { ...en, ...enTools }, de: { ...de, ...deTools } },
})
