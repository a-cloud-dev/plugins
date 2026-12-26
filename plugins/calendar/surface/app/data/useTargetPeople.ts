import { useEffect, useState } from 'react'
import type { PersonMatch } from '@/ui/PersonPicker'
import { findGuests, findParties } from './people'

const PAUSE_MS = 200

type Find = (query: string) => Promise<readonly PersonMatch[]>

const guests: Find = async (query) => (await findGuests(query)).map(({ id, address, name }) => ({ id, address, name }))
const accounts: Find = async (query) => (await findParties(query)).filter((party) => party.kind === 'user').map(({ id, address, name }) => ({ id, address, name }))

function useFound(find: Find, query: string): readonly PersonMatch[] {
  const [found, setFound] = useState<readonly PersonMatch[]>([])
  useEffect(() => {
    let isLatest = true
    const timer = setTimeout(() => {
      find(query).then(
        (people) => isLatest && setFound(people),
        () => isLatest && setFound([]),
      )
    }, PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [find, query])
  return found
}

export const useTargetPeople = (query: string) => useFound(guests, query)
export const useAccountPeople = (query: string) => useFound(accounts, query)
