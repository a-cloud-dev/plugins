import { useRef, useState, useT } from '@a-cloud/ui'
import { get } from '../generated.ts'
import type { Browsing } from './useShelf.ts'

type Offer = { words: string; label: string; about: string }

const ABOUT = ['sender', 'kind', 'tag', 'own', 'field', 'word', 'empty'] as const
const ICONS = { sender: 'user', kind: 'document', tag: 'tag', own: 'list', field: 'filter', word: 'search', empty: 'filter' } as const

export function useOffers({ act, seek }: Browsing) {
  const t = useT()
  const [offers, setOffers] = useState<Offer[]>([])
  const last = useRef('')
  const look = async (words: string) => {
    last.current = words
    if (words.trim() === '') return setOffers([])
    const next = await act.ask<Offer[]>('get', get('/suggested'), { words, language: t('language') })
    if (last.current === words) setOffers(next ?? [])
  }
  const type = (words: string) => {
    seek(words)
    void look(words)
  }
  const hits = offers.map(({ label, about }, at) => {
    const kind = ABOUT.find((one) => one === about) ?? 'word'
    return { id: `offer-${at}`, label, note: t(`offer.${kind}`), icon: ICONS[kind] }
  })
  const choose = (id: string) => {
    const offer = offers.find((_, at) => id === `offer-${at}`)
    if (offer) type(offer.words)
  }
  return { hits, type, choose }
}
