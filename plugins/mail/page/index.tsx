import { definePlugin } from '@a-cloud/ui'
import { ComposeWindows } from './parts/ComposeWindow.tsx'
import { Mail } from './screens/Mail.tsx'
import { OriginalView } from './screens/OriginalView.tsx'
import { SetupView } from './screens/SetupView.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({
  views: { Mail, Original: OriginalView, Setup: SetupView },
  windows: ComposeWindows,
  messages: { en, de },
})
