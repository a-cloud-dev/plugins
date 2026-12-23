import { RichText, useEffect, useRef, type Doc } from '@a-cloud/ui'
import { boxes } from '../shared/doc.ts'
import { reading } from '../shared/reading.ts'
import type { Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'

type Props = { label: string; doc: Doc | null; images?: Picture[]; pages?: Node[]; onTick?: (item: number, done: boolean) => void }

type TextProps = { label: string; doc: Doc; images: Picture[]; first: number; onTick?: (item: number, done: boolean) => void }

function ReadText({ label, doc, images, first, onTick }: TextProps) {
  const seen = useRef<boolean[]>([])
  useEffect(() => {
    seen.current = boxes(doc)
  }, [doc])
  const check = (next: Doc | null) => {
    const now = boxes(next)
    const before = seen.current
    seen.current = now
    now.forEach((done, item) => (done === before[item] ? undefined : onTick?.(first + item, done)))
  }
  return <RichText label={label} value={doc} images={images} readOnly onCheck={onTick && boxes(doc).length > 0 ? check : undefined} />
}

export function Reader({ label, doc, images = [], pages = [], onTick }: Props) {
  const parts = reading(doc)
  const firstOf = (at: number) => parts.slice(0, at).reduce((sum, one) => sum + (one.kind === 'text' ? boxes(one.doc).length : 0), 0)
  return parts.map((part, at) => (part.kind === 'text' ? <ReadText key={at} label={label} doc={part.doc} images={images} first={firstOf(at)} onTick={onTick} /> : <Children key={at} pages={pages} />))
}
