import type { Guest } from './editorDraft'

export type Named = { guests: readonly Guest[]; unclear: readonly string[] }

export const NOBODY: Named = { guests: [], unclear: [] }

export const isMailAddress = (text: string) => /^[^\s/:@]+@[^\s/:@]+$/.test(text)
const wordsOf = (name: string) => name.toLocaleLowerCase().split(/\s+/).filter(Boolean)

export function peopleCalled(name: string, people: readonly Guest[]): Guest[] {
  const words = wordsOf(name)
  for (let length = words.length; length > 0; length -= 1) {
    const wanted = words.slice(0, length)
    const found = people.filter((person) => {
      const parts = wordsOf(person.name)
      return wanted.every((word) => parts.includes(word))
    })
    if (found.length > 0) return found
  }
  return []
}

export function namedAmong(names: readonly string[], people: readonly Guest[]): Named {
  const found = names.map((name) => ({ name, people: isMailAddress(name) ? [{ id: name.toLowerCase(), name, email: name }] : peopleCalled(name, people) }))
  const guests = new Map(found.flatMap((entry) => (entry.people.length === 1 ? entry.people : [])).map((guest) => [guest.id, guest]))
  return { guests: [...guests.values()], unclear: found.filter((entry) => entry.people.length > 1).map((entry) => entry.name) }
}
