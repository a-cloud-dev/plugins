const HEAD = ['english hyphen.tex', '=usenglish', '=USenglish', '=american', 'dumylang dumyhyph.tex', 'nohyphenation zerohyph.tex']

const settingsOf = (line) => Object.fromEntries([...line.matchAll(/(\w+)=(\S*)/g)].map(([, name, value]) => [name, value]))

export function languages(all, names, has) {
  const lines = names.flatMap((name) => all.get(name).execute)
  const added = lines.filter((line) => line.startsWith('AddHyphen')).map(settingsOf)
  const listed = added
    .filter(({ file, databases = 'dat,def' }) => has(file) && databases.split(',').includes('dat'))
    .flatMap(({ name, file, synonyms = '' }) => [`${name} ${file}`, ...synonyms.split(',').filter(Boolean).map((other) => `=${other}`)])
  return `${[...HEAD, ...listed].join('\n')}\n`
}

export function definitions(all, names, has) {
  const lines = names.flatMap((name) => all.get(name).execute)
  const added = lines.filter((line) => line.startsWith('AddHyphen')).map(settingsOf).filter(({ file }) => has(file))
  const one = (name, file, left, right) => `\\addlanguage{${name}}{${file}}{}{${left}}{${right}}`
  const listed = added.flatMap(({ name, file, lefthyphenmin = '2', righthyphenmin = '3', synonyms = '' }) =>
    [name, ...synonyms.split(',').filter(Boolean)].map((called) => one(called, file, lefthyphenmin || '2', righthyphenmin || '3')),
  )
  return `%% e-TeX V2.2\n${[one('USenglish', 'hyphen', 2, 3), one('english', 'hyphen', 2, 3), ...listed].join('\n')}\n\\uselanguage {USenglish}\n`
}
