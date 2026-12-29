import { definePlugin } from '@a-cloud/ui'
import { Timeline } from './screens/Timeline.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Timeline }, messages: { en, de } })
