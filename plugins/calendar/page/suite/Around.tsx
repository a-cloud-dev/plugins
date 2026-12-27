import { Toast } from '@a-cloud/ui'
import type { CalendarInfo } from '@/engine/model'
import type { Told, SuiteState } from './env.ts'
import { ManagingDialog } from './Managing.tsx'
import { Exported } from './Notes.tsx'
import { Overlay } from './Overlay.tsx'
import { Paper } from './Paper.tsx'
import type { Files } from './useFiles.ts'
import type { Windows } from './useWindows.ts'

type Props = { windows: Windows; files: Files; calendars: readonly CalendarInfo[]; paper: Pick<Parameters<typeof Paper>[0], 'title' | 'shown'>; day: number; reload: () => Promise<void>; tell: SuiteState['tell']; goto: (day: number) => void }

export function Around({ windows, files, calendars, paper, day, reload, tell, goto }: Props) {
  const { managing, manage, overlay, lay, isPrinting, setPrinting } = windows
  return (
    <>
      {isPrinting ? <Paper {...paper} onDone={() => setPrinting(false)} /> : null}
      <ManagingDialog managing={managing} calendars={calendars} reload={reload} tell={tell} onClose={() => manage(null)} />
      <Overlay shown={overlay} day={day} onGo={goto} tell={tell} onClose={() => lay(null)} />
      <Exported open={files.isWaiting} onClose={files.close} />
    </>
  )
}

export function Telling({ told }: { told: Told | null }) {
  if (!told) return null
  const { at, message, action, second } = told
  return <Toast key={at} message={message.slice(0, 500)} {...(action ? { action: action.label, onAction: action.run } : {})} {...(second ? { second: second.label, onSecond: second.run } : {})} />
}
