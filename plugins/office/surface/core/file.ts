export type OpenFile = {
  file: string
  name: string
  kind: 'document' | 'sheet' | 'slides'
  size: number
  writable: boolean
  person: string
  options: string
}
