import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { ReactNode, RefObject } from 'react'
import type { OpenFile } from '../core/file.ts'
import type { Params, Session } from '../core/session.ts'
import type { Words } from '../core/words.ts'
import type { Format } from '../ui/Export.tsx'
import type { FormSpec } from '../ui/FormDialog.tsx'
import type { Action, Tab } from '../ui/ribbon.ts'
import type { Start } from './opened.ts'
import type { Correcting } from './options.ts'

export type Area = SurfaceArea<OpenFile>
export type Key = { key: string; alt?: boolean; plain?: boolean; shift?: boolean; lang?: 'de'; id: string }

export type Setting<S extends Session> = {
  session: S
  state: ReturnType<S['store']['get']>
  file: OpenFile
  dark: boolean
  readOnly: boolean
  field: RefObject<HTMLTextAreaElement | null>
  run: (action: Action) => void
  keep: (part: string, extension: string, bytes: Uint8Array<ArrayBuffer>) => Promise<void>
}

export type Parts = {
  tabs: readonly Tab[]
  body: ReactNode
  below?: ReactNode
  status: ReactNode
  zoom: number
  onZoom: (zoom: number) => void
  properties: ReactNode
  comments: boolean
  form: (name: string, params: Params) => FormSpec | Promise<FormSpec | null> | null
  own: Readonly<Record<string, (params: Params) => void>>
  pages: () => Promise<HTMLElement>
}

export type App<S extends Session> = Start<S> & {
  formats: readonly Format[]
  reading: ReadonlySet<string>
  shortcuts: Readonly<Record<string, string>>
  keys: readonly Key[]
  named: Readonly<Record<string, string>>
  words: { back: Words }
  correcting?: Correcting
  use: (setting: Setting<S>) => Parts
}
