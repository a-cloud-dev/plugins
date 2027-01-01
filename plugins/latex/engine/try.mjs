import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { Desk } from './worker/typeset.ts'
import { filesIn, toolsOf } from './node.mjs'

const [format, into, ...folders] = process.argv.slice(2)
const here = new URL('.', import.meta.url).pathname
const tools = toolsOf(resolve(here, '../surface/assets/tex'), `${here}built/programs`)
let failures = 0
for (const folder of folders) {
  const desk = new Desk(tools)
  desk.put(new Map(filesIn(folder)), [])
  const steps = []
  const { pdf, log, helpers, isDone, hasFailed } = await desk.typeset({ main: 'main.tex', format, isDraft: false, stopsAtFirst: false }, (step) => steps.push(step))
  if (!pdf || !isDone || hasFailed) failures += 1
  const wrong = log.split('\n').filter((line) => /^(!|\S+:\d+: )|Missing character|undefined (references|citations)|Font .* not (found|loadable)/.test(line))
  console.log(`${folder} ${format}: ${steps.join(' ')}, ${pdf?.length ?? 'no'} bytes, done ${isDone}, failed ${hasFailed}`)
  for (const line of [...wrong.slice(0, 6), ...helpers.filter(({ failed }) => failed).map(({ said }) => said.slice(0, 500))]) console.log(`  ${line}`)
  if (pdf && into !== '-') writeFileSync(`${into}/${folder.replaceAll('/', '-')}-${format}.pdf`, pdf)
}
process.exitCode = failures ? 1 : 0
