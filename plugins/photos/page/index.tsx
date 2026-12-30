import { definePlugin } from '@a-cloud/ui'
import { Duplicates } from './screens/Duplicates.tsx'
import { Map } from './screens/Map.tsx'
import { People } from './screens/People.tsx'
import { Timeline } from './screens/Timeline.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Duplicates, Map, People, Timeline }, messages: { en, de } })
