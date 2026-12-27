import { useState, useVisit } from '@a-cloud/ui'
import type { Link } from '@/engine/model'
import { fileKey } from '@/ui/links'
import type { SuiteState } from './env.ts'

export type Files = { isWaiting: boolean; close: () => void; give: (address: string) => void; giveLink: (link: Link, event: string | null) => void }

export function useFiles({ env, tell }: SuiteState, isExported: boolean): Files {
  const visit = useVisit()
  const [isWaiting, setWaiting] = useState(isExported)
  const fetchFile = async (address: string) => {
    const errors = await visit('get', address, undefined, { download: 'export' })
    if (errors.download === 'late') setWaiting(true)
    else if (Object.keys(errors).length > 0) tell(env.t('cal.export.failed'))
  }
  const give = (address: string) => void fetchFile(address)
  return {
    isWaiting,
    close: () => {
      setWaiting(false)
      void visit('get', '/')
    },
    give,
    giveLink: ({ href }, event) => give(`/files/${encodeURIComponent(fileKey(href) ?? '')}${event ? `?event=${encodeURIComponent(event)}` : ''}`),
  }
}
