import { useEffect, useRef, type RefObject } from 'react'

const hasFiles = (event: DragEvent): boolean => event.dataTransfer?.types.includes('Files') ?? false

export function useDropping(composer: RefObject<HTMLElement | null>, hint: string, onFiles: (files: FileList) => void) {
  const add = useRef(onFiles)
  add.current = onFiles
  useEffect(() => {
    const place = composer.current?.closest<HTMLElement>('.thread, .main')
    if (!place) return
    const leave = () => delete place.dataset.drop
    const over = (event: DragEvent) => {
      if (!hasFiles(event)) return
      event.preventDefault()
      place.dataset.drop = hint
    }
    const out = (event: DragEvent) => {
      if (!(event.relatedTarget instanceof Node && place.contains(event.relatedTarget))) leave()
    }
    const drop = (event: DragEvent) => {
      leave()
      if (!hasFiles(event) || !event.dataTransfer) return
      event.preventDefault()
      add.current(event.dataTransfer.files)
    }
    place.addEventListener('dragover', over)
    place.addEventListener('dragleave', out)
    place.addEventListener('drop', drop)
    return () => {
      leave()
      place.removeEventListener('dragover', over)
      place.removeEventListener('dragleave', out)
      place.removeEventListener('drop', drop)
    }
  }, [hint])
}
