import { readFile, writeFile } from 'node:fs/promises'

const [engine, pages] = process.argv.slice(2)
const { cleaned } = await import(`${engine}/clean.ts`)
const { leanOf, straightened } = await import(`${engine}/lean.ts`)
const made = await readFile(`${pages}/pages.json`, 'utf8')
for (const name of Object.keys(JSON.parse(made))) {
  const file = await readFile(`${pages}/${name}.pgm`)
  const [, wide, high] = file.subarray(0, 20).toString('latin1').split(/\s/).map(Number)
  const head = `P5\n${wide} ${high}\n255\n`
  const begun = performance.now()
  const clean = cleaned(new Uint8Array(file.subarray(head.length)), wide, high)
  const lean = leanOf(clean, wide, high)
  await writeFile(`${pages}-clean/${name}.pgm`, Buffer.concat([Buffer.from(head), straightened(clean, wide, high, lean)]))
  console.log(name, lean, `${((performance.now() - begun) / 1000).toFixed(2)} s`)
}
