import { definePlugin } from '@a-cloud/ui'
import { Shelf } from './screens/Shelf.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Shelf }, messages: { en, de } })
