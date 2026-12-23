import { useEffect, useState } from 'react'
import type { PersonMatch } from '@/ui/PersonPicker'
import { findParties } from './people'

const PAUSE_MS = 200

export function useTargetPeople(query: string): readonly PersonMatch[] {
  const [found, setFound] = useState<readonly PersonMatch[]>([])
  useEffect(() => {
    let isLatest = true
    const timer = setTimeout(() => {
      findParties(query).then(
        (parties) => {
          if (!isLatest) return
          setFound(parties.filter((party) => party.kind === 'user').map((party) => ({ id: party.id, address: party.address, name: party.name })))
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
