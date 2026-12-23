import { RichText, type Doc } from '@a-cloud/ui'
import { reading } from '../shared/reading.ts'
import type { Node, Picture } from '../shared/types.ts'
import { Children } from './Children.tsx'

type Props = { label: string; doc: Doc | null; images?: Picture[]; pages?: Node[] }

export function Reader({ label, doc, images = [], pages = [] }: Props) {
  return reading(doc).map((part, at) => (part.kind === 'text' ? <RichText key={at} label={label} value={part.doc} images={images} readOnly /> : <Children key={at} pages={pages} />))
}
