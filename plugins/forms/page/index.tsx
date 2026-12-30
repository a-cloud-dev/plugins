import { definePlugin } from '@a-cloud/ui'
import { Edit } from './screens/Edit.tsx'
import { Home } from './screens/Home.tsx'
import { Look } from './screens/Look.tsx'
import { de } from './texts/de/index.ts'
import { en } from './texts/en/index.ts'

definePlugin({ views: { Home, Edit, Look }, messages: { en, de } })
