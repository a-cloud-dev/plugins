import type { Session } from '../core/session.ts'
import { Store } from '../core/store.ts'

export type Learned = { word: string; known: boolean }

export function wordsFrom(content: string): string[] {
  try {
    const { words = [] } = JSON.parse(content) as { words?: string[] }
    return words
  } catch {
    return []
  }
}

export class Vocabulary {
  readonly store: Store<{ words: readonly string[] }>

  constructor(
    content: string,
    private send: (learned: Learned) => void,
  ) {
    this.store = new Store({ words: wordsFrom(content) })
  }

  async apply(session: Session): Promise<void> {
    const { words } = this.store.get()
    if (words.length) await session.run('spell.learn', { words })
  }

  add(session: Session, word: string): Promise<unknown> {
    return this.change(session, { word, known: true })
  }

  remove(session: Session, word: string): Promise<unknown> {
    return this.change(session, { word, known: false })
  }

  private change(session: Session, learned: Learned): Promise<unknown> {
    const others = this.store.get().words.filter((word) => word !== learned.word)
    const words = learned.known ? [...others, learned.word].toSorted((one, two) => one.localeCompare(two)) : others
    this.store.set({ words })
    this.send(learned)
    return session.run('spell.learn', { words })
  }
}
