import { useSyncExternalStore } from 'react'

type Gallery = { parentId: number | null } | null

let gallery: Gallery = null
const listeners = new Set<() => void>()

function subscribe(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

function update(next: Gallery): void {
  gallery = next
  listeners.forEach((listener) => listener())
}

export function requestTemplateGallery(parentId: number | null): void {
  update({ parentId })
}

export function closeTemplateGallery(): void {
  update(null)
}

export function useTemplateGallery(): Gallery {
  return useSyncExternalStore(subscribe, () => gallery, () => null)
}
