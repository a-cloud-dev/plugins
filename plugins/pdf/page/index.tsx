import { definePlugin } from '@a-cloud/ui'
import { Editor } from './screens/Editor.tsx'
import { Start } from './screens/Start.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Start, Editor }, messages: { en, de } })
