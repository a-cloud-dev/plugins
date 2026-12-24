import { useEffect, useShared } from '@a-cloud/ui'

export type Offer = { id: string; label: string; run: () => void }

export const NAMED = 'offers.named'

type Source = 'issue' | 'add' | 'head'

const ORDER: Source[] = ['issue', 'add', 'head']

const lists = new Map<Source, Offer[]>()

export const offered = (): Offer[] => ORDER.flatMap((source) => lists.get(source) ?? [])

const named = () => offered().map((offer) => offer.label).join('\n')

export function useOffers(source: Source, offers: Offer[]) {
  const [, tell] = useShared<string>(NAMED, '')
  useEffect(() => {
    lists.set(source, offers)
    tell(named())
    return () => {
      lists.delete(source)
    }
  })
  useEffect(() => () => tell(named()), [])
}
