import { useAct, useState, useT, useVisit, type useSurface } from '@a-cloud/ui'

export type Kind = 'pdf' | 'png' | 'csv'
type Where = { kind: Kind; folder: string; isFiles: boolean }
export type Output = {
  busy: boolean
  message: string
  late: boolean
  kept: Kind | undefined
  asking: Kind | undefined
  save: (kind: Kind) => void
  keep: (kind: Kind, folder?: string) => void
  ask: (kind: Kind | undefined) => void
  made: (kind: string, file: string) => void
  failed: (why: string) => void
  close: () => void
}

export function useOutput(chart: number, surface: ReturnType<typeof useSurface>): Output {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const [waiting, wait] = useState<Where>()
  const [asking, ask] = useState<Kind>()
  const [kept, setKept] = useState<Kind>()
  const [late, setLate] = useState(false)
  const base = `/c/${chart}/export`

  const send = async ({ kind, folder, isFiles }: Where, files: string[]) => {
    if (!isFiles) {
      const errors = await visit('post', base, { kind }, { files, only: ['made'], download: 'made' })
      setLate(errors.download !== undefined)
      const why = Object.entries(errors).find(([field]) => field !== 'download')?.[1]
      act.say(why ?? '')
    } else {
      const errors = await visit('post', `${base}/files`, folder === '' ? { kind } : { kind, folder }, { files, only: ['kept'] })
      const why = Object.values(errors)[0]
      if (errors.folder === 'where') ask(kind)
      else if (why !== undefined) act.say(why)
      else setKept(kind)
    }
    wait(undefined)
  }
  const begin = (where: Where) => {
    act.say('')
    setLate(false)
    setKept(undefined)
    ask(undefined)
    wait(where)
    if (where.kind === 'csv') void send(where, [])
    else surface.send('make', where.kind)
  }
  return {
    busy: waiting !== undefined,
    message: act.message,
    late,
    kept,
    asking,
    ask,
    save: (kind) => begin({ kind, folder: '', isFiles: false }),
    keep: (kind, folder = '') => begin({ kind, folder, isFiles: true }),
    made: (kind, file) => {
      if (waiting?.kind === kind) void send(waiting, [file])
    },
    failed: (why) => {
      ask(undefined)
      wait(undefined)
      act.say(t(`export.failed.${why}`))
    },
    close: () => (act.say(''), setKept(undefined)),
  }
}
