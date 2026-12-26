import { useEffect } from 'react'
import { Store } from './store.ts'

export const sought = new Store<{ text: string | null }>({ text: null })

export function useSought(search: (text: string) => void): void {
  useEffect(() => {
    const take = () => {
      const { text } = sought.get()
      if (text === null) return
      sought.set({ text: null })
      search(text)
    }
    take()
    return sought.subscribe(take)
  }, [])
}
