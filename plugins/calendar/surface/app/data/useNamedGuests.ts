import { useEffect, useState } from 'react'
import { isMailAddress, namedAmong, NOBODY, type Named } from '../state/named'
import { findParties } from './people'

const PAUSE_MS = 150

async function lookUp(names: readonly string[]): Promise<Named> {
  const firsts = [...new Set(names.filter((name) => !isMailAddress(name)).map((name) => name.split(/\s+/)[0] ?? ''))].filter(Boolean)
  const parties = (await Promise.all(firsts.map(findParties))).flat()
  const people = new Map(parties.filter((party) => party.kind === 'user').map((party) => [party.id, { id: party.id, name: party.name, email: party.address }]))
  return namedAmong(names, [...people.values()])
}

export function useNamedGuests(names: readonly string[]): Named {
  const asked = names.join('\n')
  const [found, setFound] = useState({ asked: '', named: NOBODY })
  useEffect(() => {
    if (asked === '') return
    let isLatest = true
    const keep = (named: Named) => isLatest && setFound({ asked, named })
    const timer = setTimeout(() => void lookUp(asked.split('\n')).then(keep, () => keep(NOBODY)), PAUSE_MS)
    return () => {
      isLatest = false
      clearTimeout(timer)
    }
  }, [asked])
  return found.asked === asked ? found.named : NOBODY
}
