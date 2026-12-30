import { definePlugin } from '@a-cloud/ui'
import { Answers } from './screens/Answers.tsx'
import { Brands } from './screens/Brands.tsx'
import { Edit } from './screens/Edit.tsx'
import { Home } from './screens/Home.tsx'
import { Fill } from './screens/Fill.tsx'
import { Look } from './screens/Look.tsx'
import { Settings } from './screens/Settings.tsx'
import { de } from './texts/de/index.ts'
import { en } from './texts/en/index.ts'

definePlugin({ views: { Answers, Brands, Home, Edit, Fill, Look, Settings }, messages: { en, de } })
