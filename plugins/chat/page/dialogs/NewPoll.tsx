import { Button, Dialog, Form, Row, Switch, TextField, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'

const MOST = 10

export const withRoom = (options: string[]): string[] => (options.length < MOST && options.at(-1)?.trim() !== '' ? [...options, ''] : options)

export function NewPoll({ room, act, onClose }: { room: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [question, setQuestion] = useState('')
  const [options, setOptions] = useState(['', '', ''])
  const [many, setMany] = useState(false)
  const [named, setNamed] = useState(false)
  const [problem, setProblem] = useState('')
  const [busy, setBusy] = useState(false)
  const [key] = useState(newKey)
  const given = new Set(options.map((option) => option.trim()).filter(Boolean))
  const change = (at: number, text: string) => setOptions(withRoom(options.map((option, index) => (index === at ? text : option))))
  const create = async () => {
    setBusy(true)
    const { ok, reason } = await act.ask<Outcome>(post(`/c/${room}/poll`), { question, options, many, named, key })
    setBusy(false)
    if (ok) onClose()
    else setProblem(reason)
  }
  return (
    <Dialog title={t('poll.new')} open onClose={onClose}>
      <Form label={t('poll.new')} onSubmit={() => void create()}>
        <TextField label={t('poll.question')} value={question} onChange={setQuestion} error={problem === '' ? undefined : problem} maxLength={300} required />
        {options.map((option, at) => <TextField key={at} label={t('poll.option').replace('{number}', String(at + 1))} value={option} onChange={(text) => change(at, text)} maxLength={120} />)}
        <Switch label={t('poll.many')} checked={many} onChange={setMany} />
        <Switch label={t('poll.named')} checked={named} onChange={setNamed} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || question.trim() === '' || given.size < 2}>{t('poll.send')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
