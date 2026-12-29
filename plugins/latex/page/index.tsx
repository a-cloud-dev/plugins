import { definePlugin } from '@a-cloud/ui'
import { Desk } from './screens/Desk.tsx'
import { Open } from './screens/Open.tsx'
import { Projects } from './screens/Projects.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Projects, Desk, Open }, messages: { en, de } })
