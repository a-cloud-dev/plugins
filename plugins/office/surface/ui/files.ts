export async function base64(file: Blob): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer())
  let binary = ''
  for (let at = 0; at < bytes.length; at += 0x8000) binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000))
  return btoa(binary)
}

export function choosePictures(done: (files: readonly File[]) => void): void {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = 'image/*'
  input.multiple = true
  input.onchange = () => done([...(input.files ?? [])])
  input.click()
}

function decoded(bytes: ArrayBuffer): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes)
  } catch {
    return new TextDecoder('windows-1252').decode(bytes)
  }
}

export function chooseText(): Promise<{ name: string; text: string } | null> {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.csv,.tsv,.txt,text/csv,text/tab-separated-values,text/plain'
  return new Promise((done) => {
    input.oncancel = () => done(null)
    input.onchange = () => {
      const file = input.files?.[0]
      void file?.arrayBuffer().then((bytes) => done({ name: file.name, text: decoded(bytes) }))
    }
    input.click()
  })
}
