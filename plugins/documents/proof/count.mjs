import { readFile } from 'node:fs/promises'
import { NUMBERS } from './bills.mjs'
import { share } from './score.mjs'

const [folder, start] = process.argv.slice(2)
const KINDS = {
  amounts: /(?<![\d.,])\d{1,3}(?:\.\d{3})*,\d{2}(?![\d.,]\d)/g,
  dates: /(?<![\d.])\d{2}\.\d{2}\.\d{4}(?!\d)/g,
  ibans: /DE\d{2}(?: \d{4}){4} \d{2}/g,
}
const sums = new Map()
const add = (kind, right, all) => {
  const [a, b] = sums.get(kind) ?? [0, 0]
  sums.set(kind, [a + right, b + all])
}
const both = (wanted, read) => {
  const left = [...read]
  return wanted.filter((value) => {
    const at = left.indexOf(value)
    if (at >= 0) left.splice(at, 1)
    return at >= 0
  }).length
}
for (const name of Object.keys(NUMBERS).filter((name) => name.startsWith(start))) {
  for (const dots of [200, 300]) {
    const truth = await readFile(`${folder}/${name}.txt`, 'utf8')
    const read = await readFile(`${folder}/${name}-${dots}.read`, 'utf8')
    const { words, right, missed } = share(truth, read)
    add('words', right, words)
    for (const [kind, form] of Object.entries(KINDS)) {
      const wanted = truth.match(form) ?? []
      const found = read.match(form) ?? []
      const good = both(wanted, found)
      add(kind, good, wanted.length)
      add(`${kind} read, but wrong`, found.length - good, found.length)
    }
    add('numbers', read.split(/\s+/).includes(NUMBERS[name]) ? 1 : 0, 1)
    if (start === 'tuned') console.log(name, dots, `${((right / words) * 100).toFixed(1)} %`, missed.slice(0, 12).join(' | '))
  }
}
for (const [kind, [right, all]] of sums) console.log(kind.padEnd(26), right, 'of', all, `${((right / all) * 100).toFixed(1)} %`)
