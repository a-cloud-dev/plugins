const DESK = '/w/'
const TOLD = /(?<=^|\()((?:\.{1,2}\/|\/w\/)[^\s():]+)/gm

export const folderOf = (main: string): string => main.slice(0, main.lastIndexOf('/') + 1)
export const within = (path: string, folder: string): string => (path.startsWith(folder) ? path.slice(folder.length) : `${DESK}${path}`)

export function fromRoot(path: string, folder: string): string {
  const parts: string[] = []
  const whole = path.startsWith(DESK) ? path.slice(DESK.length) : `${folder}${path}`
  for (const part of whole.split('/')) {
    if (part === '..') parts.pop()
    else if (part !== '.' && part !== '') parts.push(part)
  }
  return `./${parts.join('/')}`
}

export function logFromRoot(log: string, folder: string): string {
  return folder === '' ? log : log.replace(TOLD, (path) => fromRoot(path, folder))
}

async function through(bytes: Uint8Array, way: CompressionStream | DecompressionStream): Promise<Uint8Array> {
  return new Uint8Array(await new Response(new Blob([new Uint8Array(bytes)]).stream().pipeThrough(way)).arrayBuffer())
}

export async function placesFromRoot(synctex: Uint8Array | undefined, folder: string): Promise<Uint8Array | undefined> {
  if (!synctex || folder === '') return synctex
  const said = new TextDecoder().decode(await through(synctex, new DecompressionStream('gzip')))
  const made = said.replace(/^(Input:\d+:)(\/w\/.*)$/gm, (_whole, start: string, path: string) => `${start}${DESK}${fromRoot(path, folder)}`)
  return through(new TextEncoder().encode(made), new CompressionStream('gzip'))
}
