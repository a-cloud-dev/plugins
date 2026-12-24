export const A_PIECE = 16 * 1024 * 1024
export const LARGEST = 60 * 1024 * 1024
const WINDOW = 1024 * 1024
const OVERLAP = 2048
const MARK = /\n\r?\n(?=From [^\n]*\d:\d)/

const textOf = async (file: Blob, start: number, end: number): Promise<string> => new TextDecoder('latin1').decode(await file.slice(start, end).arrayBuffer())

export const isBox = async (file: Blob): Promise<boolean> => /^\s*From [^\n]*\d:\d/.test(await textOf(file, 0, OVERLAP))

export async function endOf(file: Blob, start: number, size = A_PIECE, window = WINDOW): Promise<number> {
  if (start + size >= file.size || !(await isBox(file))) return file.size
  const step = Math.max(1, window - OVERLAP)
  for (let from = start + size; from < file.size; from += step) {
    const found = MARK.exec(await textOf(file, from, from + window))
    if (found) return from + found.index + found[0].length
  }
  return file.size
}
