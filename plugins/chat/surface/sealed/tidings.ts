import type { MessageView, SealedRoom } from '../../page/generated.ts'
import type { Arrival } from './arrivals.ts'

export const EMPTY: Omit<MessageView, 'id' | 'person' | 'name' | 'at' | 'room'> = {
  cursor: 0, kind: 'newDevice', about: '', text: '', file: null, edited: false, mine: false, to_me: false, key: '', thread: null, replies: 0, quote: null, reactions: [], saved: false, pinned: false, level: '', poll: null, origin: null, sealed: null, change: null,
}

export function withArrivals(messages: MessageView[], arrivals: Arrival[], { me, room, people }: SealedRoom): MessageView[] {
  const [first] = messages
  const told = arrivals.flatMap(({ person, device, at }): MessageView[] => {
    const keeper = people.find((one) => one.id === person)
    if (at === null || !keeper || person === me || (first && at < first.at)) return []
    return [{ ...EMPTY, id: `device-${device}`, room, person, name: keeper.name, at }]
  })
  return told.length === 0 ? messages : [...messages, ...told].sort((one, other) => Date.parse(one.at) - Date.parse(other.at))
}
