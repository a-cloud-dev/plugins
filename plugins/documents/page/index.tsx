import { definePlugin } from '@a-cloud/ui'
import { Pointed } from './screens/Pointed.tsx'
import { Shelf } from './screens/Shelf.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Shelf, Pointed }, messages: { en, de } })
