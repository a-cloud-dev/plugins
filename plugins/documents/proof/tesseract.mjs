import { readFile, writeFile } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { share } from './score.mjs'

const [pages, core, models, languages, only] = process.argv.slice(2)
const require = createRequire(import.meta.url)
const module = await require(`${core}/tesseract-core-simd-lstm.js`)({ print: () => {}, printErr: () => {} })
module.FS.mkdir('/m')
for (const name of languages.split('+')) module.FS.writeFile(`/m/${name}.traineddata`, await readFile(`${models}/${name}.traineddata`))
const api = new module.TessBaseAPI()
if (api.Init('/m', languages, 1) !== 0) throw new Error('no model')
const made = JSON.parse(await readFile(`${pages}/pages.json`, 'utf8'))
let [all, right, time] = [0, 0, 0]
for (const [name, text] of Object.entries(made)) {
  if (only && !only.split(',').includes(name)) continue
  module.FS.writeFile('/input', await readFile(`${pages}/${name}.pgm`))
  const begun = performance.now()
  if (api.SetImageFile(1, 0) !== 0) throw new Error('no picture')
  api.SetSourceResolution(name.endsWith('200') ? 200 : 300)
  if (api.Recognize(null) !== 0) throw new Error('not read')
  const read = api.GetUTF8Text()
  const took = (performance.now() - begun) / 1000
  const found = share(await readFile(`${pages}/${text}.txt`, 'utf8'), read)
  await writeFile(`${pages}/${name}.${languages}.read`, read)
  all += found.words; right += found.right; time += took
  console.log(name.padEnd(22), `${took.toFixed(2)} s`, `${((100 * found.right) / found.words).toFixed(1)} %`, found.missed.slice(0, 9).join(' '))
}
console.log(languages, `${((100 * right) / all).toFixed(1)} %`, `${time.toFixed(1)} s`, `${(module.HEAPU8.length / 2 ** 20).toFixed(0)} MiB`)
