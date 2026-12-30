import { useState, useT } from '@a-cloud/ui'
import { post, type Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'

export type Reaching = { isOffered: boolean; isAsking: boolean; begin: () => void; answer: (answer: { given?: boolean }) => void; leave: () => void }

export function useReach({ reach }: Shelf, { act }: Browsing): Reaching {
  const t = useT()
  const [isAsking, setAsking] = useState(false)
  const start = async () => {
    const started = await act.run('post', post('/reach'))
    if (started) act.say(t('reach.started'))
  }
  return {
    isOffered: reach === 'unasked' || reach === 'given',
    isAsking,
    begin: () => (reach === 'given' ? void start() : setAsking(true)),
    answer: ({ given }) => {
      setAsking(false)
      if (given) void start()
    },
    leave: () => setAsking(false),
  }
}

export function useFolders(folders: Shelf['folders']): Shelf['folders'] {
  const t = useT()
  const name = folders.some(({ reach }) => !reach) ? t('reach.others') : t('reach')
  return folders.map((folder) => (folder.reach ? { ...folder, name } : folder))
}
