import { definePlugin } from '@a-cloud/ui'
import { Binder } from './screens/Binder.tsx'
import { Pointed } from './screens/Pointed.tsx'
import { Shelf } from './screens/Shelf.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Shelf, Pointed, Binder }, messages: { en, de } })
