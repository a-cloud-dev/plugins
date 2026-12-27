import { useCall, useState, useVisit } from '@a-cloud/ui'
import { gather } from '@/data/gather'
import type { Link } from '@/engine/model'
import { fileKey } from '@/ui/links'
import type { SuiteState } from './env.ts'

export type Files = { isWaiting: boolean; close: () => void; giveCalendars: (calendar: string | null) => void; giveLink: (link: Link, event: string | null) => void }

export function useFiles({ env, tell }: SuiteState, isExported: boolean): Files {
  const visit = useVisit()
  const call = useCall()
  const [isWaiting, setWaiting] = useState(isExported)
  const fetchFile = async (address: string) => {
    const errors = await visit('get', address, undefined, { download: 'export' })
    if (errors.download === 'late') setWaiting(true)
    else if (Object.keys(errors).length > 0) tell(env.t('cal.export.failed'))
  }
  const giveAll = async (calendar: string | null) => {
    const ask = async (path: string, body: object) => (await call('post', path, body)).data
    const onShare = (share: number) => tell(env.t('cal.export.running', { percent: Math.floor(share * 100) }))
    try {
      await fetchFile(await gather({ calendar, ask, onShare }))
    } catch {
      tell(env.t('cal.export.failed'))
    }
  }
  return {
    isWaiting,
    close: () => {
      setWaiting(false)
      void visit('get', '/')
    },
    giveCalendars: (calendar) => void giveAll(calendar),
    giveLink: ({ href }, event) => void fetchFile(`/files/${encodeURIComponent(fileKey(href) ?? '')}${event ? `?event=${encodeURIComponent(event)}` : ''}`),
  }
}
