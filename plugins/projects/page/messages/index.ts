import { automation } from './automation.ts'
import { code } from './code.ts'
import { forms } from './forms.ts'
import { general } from './general.ts'
import { issue } from './issue.ts'
import { kinds } from './kinds.ts'
import { planning } from './planning.ts'
import { releases } from './releases.ts'
import { reports } from './reports.ts'
import { setup } from './setup.ts'
import { flat } from './texts.ts'
import { views } from './views.ts'

const texts = { ...automation, ...code, ...forms, ...general, ...issue, ...kinds, ...planning, ...releases, ...reports, ...setup, ...views }

export const en = flat(texts, 0)
export const de = flat(texts, 1)
