import { definePlugin } from '@a-cloud/ui'
import { Mail } from './screens/Mail.tsx'
import { OriginalView } from './screens/OriginalView.tsx'
import { SetupView } from './screens/SetupView.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({
  views: { Mail, Original: OriginalView, Setup: SetupView },
  messages: { en, de },
})
