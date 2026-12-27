import { useWords, type Words } from '../../core/words.ts'
import { Combo } from '../../ui/Combo.tsx'
import { formatName, formatParams, NUMBER_FORMATS } from '../formats.ts'
import type { Model } from '../model.ts'

const WORDS: Words = ['Number format', 'Zahlenformat']

export function FormatCombo({ model }: { model: Model }) {
  const say = useWords()
  const { format } = model.state.status.look
  const options = [...NUMBER_FORMATS.map(([name, , words]) => ({ value: name, label: say(words) })), { value: 'more', label: say(['More formats…', 'Weitere Zahlenformate …']) }]
  const choose = (name: string) => model.run(name === 'more' ? { id: 'ui.numberCells', words: WORDS } : { id: 'home.numberFormat', params: formatParams(name), words: WORDS })
  return <Combo words={WORDS} value={say(formatName(format))} width={138} disabled={model.readOnly} options={options} onChoose={choose} />
}
