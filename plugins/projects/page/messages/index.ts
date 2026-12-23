import { general } from './general.ts'
import { issue } from './issue.ts'
import { planning } from './planning.ts'
import { setup } from './setup.ts'
import { flat } from './texts.ts'

const texts = { ...general, ...issue, ...planning, ...setup }

export const en = flat(texts, 0)
export const de = flat(texts, 1)
