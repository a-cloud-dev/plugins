import { useEffect } from '@a-cloud/ui'

export type Offer = { id: string; label: string; run: () => void }

type Source = 'issue' | 'add' | 'head'

const ORDER: Source[] = ['issue', 'add', 'head']

const lists = new Map<Source, Offer[]>()

export const offered = (): Offer[] => ORDER.flatMap((source) => lists.get(source) ?? [])

export function useOffers(source: Source, offers: Offer[]) {
  useEffect(() => {
    lists.set(source, offers)
    return () => {
      lists.delete(source)
    }
  })
}
