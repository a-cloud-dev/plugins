import type { RefObject } from 'react'
import { FilePicker } from '@/ui/FilePicker'

type Props = { picker: RefObject<HTMLInputElement | null>; onFile: (file: File) => void }

export function ImportPicker({ picker, onFile }: Props) {
  return <FilePicker ref={picker} accept=".ics,.csv,text/calendar,text/csv" onFiles={(files) => files[0] && onFile(files[0])} />
}
