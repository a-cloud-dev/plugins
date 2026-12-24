import { useEffect, useState } from 'react'
import type { PersonMatch } from '@/ui/PersonPicker'
import { findGuests } from './people'

const PAUSE_MS = 200

export function useTargetPeople(query: string): readonly PersonMatch[] {
  const [found, setFound] = useState<readonly PersonMatch[]>([])
  useEffect(() => {
    let isLatest = true
    const timer = setTimeout(() => {
      findGuests(query).then(
        (parties) => {
          if (!isLatest) return
          setFound(parties.map((party) => ({ id: party.id, address: party.address, name: party.name })))
        },
        () => isLatest && setFound([]),
      )
    }, PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [query])
  return found
}
