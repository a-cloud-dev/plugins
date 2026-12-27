import { cellDialogs } from './cells.ts'
import { dataDialogs } from './data.ts'
import { equationDialogs } from './equation.tsx'
import { formulaDialogs } from './formulas.ts'
import { objectDialogs } from './objects.ts'
import { ruleDialogs } from './rules.ts'
import type { Make } from './send.ts'
import { sheetDialogs } from './sheets.ts'

export const DIALOGS: Readonly<Record<string, Make>> = { ...cellDialogs, ...sheetDialogs, ...dataDialogs, ...formulaDialogs, ...ruleDialogs, ...objectDialogs, ...equationDialogs }
