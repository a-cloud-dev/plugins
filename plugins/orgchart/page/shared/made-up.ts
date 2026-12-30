import type { Columns } from './chart.ts'

type Line = [name: string, title: string, department: string, lead: number]

export function columnsOf(lines: Line[]): Columns {
  const words = ['']
  const at = (word: string) => {
    const known = words.indexOf(word)
    return known < 0 ? words.push(word) - 1 : known
  }
  return {
    ids: lines.map((_, index) => index + 1),
    leads: lines.map((line) => line[3]),
    seconds: lines.map(() => -1),
    names: lines.map((line) => line[0]),
    titles: lines.map((line) => at(line[1])),
    departments: lines.map((line) => at(line[2])),
    places: lines.map(() => 0),
    roles: lines.map(() => 0),
    words,
    mine: [],
    total: lines.length,
    stamp: 0,
  }
}

export const company = (count: number): Columns =>
  columnsOf(Array.from({ length: count }, (_, at): Line => [`Person ${at}`, `Title ${at % 90}`, `Department ${at % 40}`, at === 0 ? -1 : Math.floor((at - 1) / (3 + (at % 5)))]))
