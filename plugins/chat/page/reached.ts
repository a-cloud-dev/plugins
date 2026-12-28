const FROM = /^(?:import|export)(?! type)[^'\n]*from '(\.[^']+)'/gm

const pathTo = (file: string, to: string): string => new URL(to, `https://page/${file.replace('./', '')}`).pathname.replace('/', './')

export function inPage(sources: Record<string, string>): string {
  const reached = new Map<string, string>()
  const follow = (file: string) => {
    const source = sources[file]
    if (source === undefined || reached.has(file)) return
    reached.set(file, source)
    for (const [, to = ''] of source.matchAll(FROM)) follow(pathTo(file, to))
  }
  follow('./index.tsx')
  return [...reached.values()].join('\n')
}
