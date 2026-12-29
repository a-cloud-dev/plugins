import { useAct as useKitAct, useCall, useState, type Act as KitAct, type Json } from '@a-cloud/ui'

type Offer = { message: string; take: () => Promise<boolean> }

export type Act = Omit<KitAct, 'ask'> & {
  offer: (message: string, take: Offer['take']) => void
  undo: (() => void) | null
}

export function useAct(): Act {
  const { ask: _, ...act } = useKitAct()
  const [offered, setOffered] = useState<Offer | null>(null)
  const offer: Act['offer'] = (message, take) => {
    act.say(message)
    setOffered({ message, take })
  }
  return { ...act, offer, undo: offered !== null && offered.message === act.message ? () => void offered.take() : null }
}

export function useAsk(): { ask: <T extends Json>(path: string, otherwise: T) => Promise<T>; failed: boolean } {
  const call = useCall()
  const [failed, setFailed] = useState(false)
  const ask = async <T extends Json>(path: string, otherwise: T) => {
    const { data } = await call('get', path)
    setFailed(data === undefined)
    return data === undefined ? otherwise : (data as T)
  }
  return { ask, failed }
}
