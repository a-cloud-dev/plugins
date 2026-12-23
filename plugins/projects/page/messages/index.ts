import { forms } from './forms.ts'
import { general } from './general.ts'
import { issue } from './issue.ts'
import { planning } from './planning.ts'
import { reports } from './reports.ts'
import { setup } from './setup.ts'
import { flat } from './texts.ts'
import { views } from './views.ts'

const texts = { ...forms, ...general, ...issue, ...planning, ...reports, ...setup, ...views }

export const en = flat(texts, 0)
export const de = flat(texts, 1)
