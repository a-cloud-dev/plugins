import { definePlugin } from '@a-cloud/ui'
import { Desk } from './screens/Desk.tsx'
import { Projects } from './screens/Projects.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Projects, Desk }, messages: { en, de } })
