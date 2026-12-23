import { insertDialogs } from './insert.ts'
import { objectDialogs } from './objects.ts'
import { pageDialogs } from './page.ts'
import { referenceDialogs } from './references.ts'
import type { Make } from './send.ts'
import { textDialogs } from './text.ts'

export const DIALOGS: Readonly<Record<string, Make>> = { ...textDialogs, ...pageDialogs, ...insertDialogs, ...referenceDialogs, ...objectDialogs }
