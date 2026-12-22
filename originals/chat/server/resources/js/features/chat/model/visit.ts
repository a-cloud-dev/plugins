export function roomOfPath(path: string): string | null {
  const match = /^\/chat\/([^/?]+)/.exec(path)
  if (!match?.[1] || match[1] === 'rooms' || match[1] === 'media' || match[1] === 'events' || match[1] === 'uploads') return null
  try {
    return decodeURIComponent(match[1])
  } catch {
    return null
  }
}

export function isOpeningOtherRoom(pending: string | null, currentRoom: string | null): boolean {
  if (pending === null) return false
  if (pending === '/chat') return currentRoom !== null
  const target = roomOfPath(pending)
  return target !== null && target !== currentRoom
}

export function isEmptyRoom(messages: readonly { kind: string }[]): boolean {
  return messages.every((message) => message.kind === 'state')
}

export function streamLabelKey(open: boolean): 'chat.reconnecting' | null {
  return open ? null : 'chat.reconnecting'
}
