const LONGEST = 100
const MOST = 100

type Split = { usable: string[]; foreign: string[] }

export function split(labels: string[]): Split {
  const usable = labels.filter((name) => name.length <= LONGEST).slice(0, MOST)
  return { usable, foreign: labels.filter((name) => !usable.includes(name)) }
}
