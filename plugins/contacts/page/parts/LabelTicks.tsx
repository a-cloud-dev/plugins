import { Button, Checkbox, NameField, Popover, Row, SearchField, Stack, Text, useState, useT } from '@a-cloud/ui'

type Props = { button: string; known: string[]; given: string[]; busy: boolean; onSave: (add: string[], remove: string[]) => void }

const AT_ONCE = 10

function Ticks({ button, known, given, busy, onSave, onDone }: Props & { onDone: () => void }) {
  const t = useT()
  const [turned, turn] = useState<Record<string, boolean>>({})
  const [naming, setNaming] = useState(false)
  const [words, setWords] = useState('')
  const names = [...new Set([...given, ...known, ...Object.keys(turned)])]
  const isTicked = (name: string) => turned[name] ?? given.includes(name)
  const wanted = names.filter((name) => name.toLowerCase().includes(words.trim().toLowerCase()))
  const shown = names.length > AT_ONCE ? wanted.slice(0, AT_ONCE) : names.toSorted((a, b) => a.localeCompare(b))
  const finish = () => {
    const changed = names.filter((name) => isTicked(name) !== given.includes(name))
    if (changed.length > 0) onSave(changed.filter(isTicked), changed.filter((name) => !isTicked(name)))
    onDone()
  }
  const create = (typed: string) => {
    setNaming(false)
    const name = names.find((one) => one.toLowerCase() === typed.trim().toLowerCase()) ?? typed.trim()
    if (name === '') return
    setWords('')
    turn({ ...turned, [name]: true })
  }
  return (
    <Popover label={button} onClose={finish}>
      <Stack gap={2}>
        {names.length > AT_ONCE ? <SearchField label={t('label.find')} value={words} onChange={setWords} /> : null}
        {shown.map((name) => (
          <Checkbox key={name} label={name} checked={isTicked(name)} onChange={(on) => turn({ ...turned, [name]: on })} />
        ))}
        {wanted.length > shown.length ? <Text tone="muted">{t('label.further')}</Text> : null}
        {naming || names.length === 0 ? (
          <NameField label={t('label.new')} placeholder={t('label.name')} initial={wanted.length === 0 ? words.trim() : undefined} onSave={create} onCancel={() => setNaming(false)} />
        ) : (
          <Row>
            <Button variant="quiet" onPress={() => setNaming(true)}>
              {t('label.new')}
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
