import { Button, Checkbox, Popover, Row, SearchField, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'

type Props = { button: string; known: string[]; given: string[]; some?: string[]; busy: boolean; onSave: (add: string[], remove: string[]) => void }

const AT_ONCE = 10

function Ticks({ button, known, given, some = [], busy, onSave, onDone }: Props & { onDone: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const [turned, turn] = useState<Record<string, boolean>>({})
  const [words, setWords] = useState('')
  const typed = words.trim()
  const names = [...new Set([...given, ...known, ...Object.keys(turned)])]
  const same = names.find((name) => name.toLowerCase() === typed.toLowerCase())
  const wanted = names.filter((name) => name.toLowerCase().includes(typed.toLowerCase()))
  const finish = () => {
    const add = names.filter((name) => turned[name] === true && !given.includes(name))
    const remove = names.filter((name) => turned[name] === false && [...given, ...some].includes(name))
    if (add.length + remove.length > 0) onSave(add, remove)
    onDone()
  }
  const take = () => {
    if (typed === '') return finish()
    setWords('')
    turn({ ...turned, [same ?? typed]: true })
  }
  return (
    <Popover label={button} onClose={finish}>
      <Stack gap={2}>
        <SearchField wide label={t('label.find')} placeholder={t('label.find')} autoFocus value={words} onChange={setWords} onSubmit={take} />
        {wanted.slice(0, AT_ONCE).map((name) => (
          <Checkbox key={name} label={name} checked={turned[name] ?? (given.includes(name) || (some.includes(name) && 'some'))} onChange={(on) => turn({ ...turned, [name]: on })} />
        ))}
        {wanted.length > AT_ONCE ? <Text tone="muted">{t('label.further')}</Text> : null}
        {typed === '' || same ? null : (
          <Row>
            <Button variant="quiet" onPress={take}>
              {fill('label.create', { name: typed })}
            </Button>
          </Row>
        )}
        <Row align="end">
          <Button variant="filled" disabled={busy} onPress={finish}>
            {t('done')}
          </Button>
        </Row>
      </Stack>
    </Popover>
  )
}

export function LabelTicks(props: Props) {
  const [round, setRound] = useState(0)
  return <Ticks key={round} {...props} onDone={() => setRound(round + 1)} />
}
