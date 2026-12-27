import { INSERT } from './insert.ts'
import { OBJECTS } from './objects.tsx'
import type { Make } from './send.ts'
import { SLIDES } from './slides.ts'
import { TEXT } from './text.ts'

export const DIALOGS: Readonly<Record<string, Make>> = { ...TEXT, ...INSERT, ...OBJECTS, ...SLIDES }
