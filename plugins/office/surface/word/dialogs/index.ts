import { insertDialogs } from './insert.ts'
import { inspectDialogs } from './inspect.ts'
import { mailDialogs } from './mail.ts'
import { objectDialogs } from './objects.ts'
import { pageDialogs } from './page.ts'
import { referenceDialogs } from './references.ts'
import { protectDialogs } from './protect.ts'
import { recipientDialogs } from './recipients.tsx'
import { styleDialogs } from './styles.ts'
import { tabDialogs } from './tabs.tsx'
import type { Make } from './send.ts'
import { textDialogs } from './text.ts'

export const DIALOGS: Readonly<Record<string, Make>> = { ...textDialogs, ...tabDialogs, ...pageDialogs, ...insertDialogs, ...referenceDialogs, ...objectDialogs, ...mailDialogs, ...recipientDialogs, ...protectDialogs, ...inspectDialogs, ...styleDialogs }
