export type OpenFile = {
  file: string
  name: string
  kind: 'document' | 'sheet' | 'slides'
  version: string
  size: number
  writable: boolean
  person: string
  options: string
  words: string
  at: string
}
