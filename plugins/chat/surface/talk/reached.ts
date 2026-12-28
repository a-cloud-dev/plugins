export function reaching(place: EventTarget) {
  let isByKeys = false
  place.addEventListener('mousedown', () => (isByKeys = false), true)
  place.addEventListener('keydown', (event) => {
    if ('key' in event && /^Arrow/.test(String(event.key))) isByKeys = true
  }, true)
  return { byKeys: () => isByKeys, now: () => void (isByKeys = true) }
}

export const reached = reaching(typeof document === 'undefined' ? new EventTarget() : document)
