import { definePlugin } from '@a-cloud/ui'
import { Board } from './screens/Board.tsx'
import { Changes } from './screens/Changes.tsx'
import { Exchange } from './screens/Exchange.tsx'
import { Settings } from './screens/Settings.tsx'
import { Start } from './screens/Start.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({ views: { Start, Board, Changes, Exchange, Settings }, messages: { en, de } })
