import { RichText, useEffect, useRef, useT, type Doc } from '@a-cloud/ui'
import { blocksOf, keysIn } from '../shared/blocks.ts'
import { listsItself } from '../shared/contents.ts'
import { boxes, isBlank } from '../shared/doc.ts'
import type { Fill, Passage, Picture } from '../shared/types.ts'

export type Marks = { shown: { id: number; quote: string; block?: string; active: boolean }[]; onOpen: (id: number) => void; onComment?: (passage: Passage) => void }

type Props = { label: string; doc: Doc | null; contents?: boolean; images?: Picture[]; fills?: Fill[]; marks?: Marks; onTick?: (item: number, done: boolean) => void }

export function Reader({ label, doc, contents = false, images = [], fills = [], marks, onTick }: Props) {
  const t = useT()
  const seen = useRef<boolean[]>([])
  useEffect(() => {
    seen.current = boxes(doc)
  }, [doc])
  if (doc === null || isBlank(doc)) return null
  const check = (next: Doc | null) => {
    const now = boxes(next)
    const before = seen.current
    seen.current = now
    now.forEach((done, item) => (done === before[item] ? undefined : onTick?.(item, done)))
  }
  return (
    <RichText
      label={label}
      value={doc}
      images={images}
      blocks={blocksOf(t, keysIn(doc), fills)}
      passages={marks?.shown}
      readOnly
      contents={contents && !listsItself(doc) ? 'beside' : undefined}
      onCheck={onTick && boxes(doc).length > 0 ? check : undefined}
      onComment={marks?.onComment}
      onPassage={marks?.onOpen}
    />
  )
}
