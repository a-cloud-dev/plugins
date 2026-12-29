import { definePlugin } from '@a-cloud/ui'
import { People } from './screens/People.tsx'
import { Timeline } from './screens/Timeline.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { People, Timeline }, messages: { en, de } })
