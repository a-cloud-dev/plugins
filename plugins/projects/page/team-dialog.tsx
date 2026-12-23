import { Button, Callout, Dialog, Form, MultiSelectField, Row, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { Buttons } from './ask.tsx'
import { post, put, remove, type GetPath } from './generated.ts'
import { numberOf, useText } from './model.ts'
import type { Person, Team } from './types.ts'

const MOST_PEOPLE = 100

type TeamDialogProps = { team: Team | null; people: Person[]; back: GetPath; onClose: () => void }

export function TeamDialog({ team, people, back, onClose }: TeamDialogProps) {
  const t = useText()
  const { act, error } = useAct()
  const [name, setName] = useState(team?.name ?? '')
  const [chosen, setChosen] = useState((team?.people ?? []).map((person) => person.id))
  const [pace, setPace] = useState(team?.pace == null ? '' : String(team.pace))
  const [removing, setRemoving] = useState(false)
  const known = new Map([...(team?.people ?? []), ...people].map((person) => [person.id, person.name || t('prj.deletedUser')]))
  const path = `/teams/${team?.id ?? 0}` as const
  const save = async () => {
    const body = { team: { name, people: chosen, pace: numberOf(pace) }, back }
    if (await (team === null ? act('post', post('/teams'), body) : act('put', put(path), body))) onClose()
  }
  const drop = async () => {
    if (await act('delete', remove(path), { back })) onClose()
  }
  if (removing) {
    return (
      <Dialog title={t('prj.team.remove')} open onClose={onClose}>
        <Text>{t('prj.team.removeHint')}</Text>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <Buttons label={t('prj.delete')} danger onYes={() => void drop()} onClose={onClose} />
      </Dialog>
    )
  }
  return (
    <Dialog title={team?.name ?? t('prj.team.new')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void save()}>
        <TextField label={t('prj.team.name')} required autoFocus maxLength={80} value={name} onChange={setName} />
        <MultiSelectField label={t('prj.team.people')} values={chosen.slice(0, MOST_PEOPLE)} options={[...known].slice(0, 500).map(([value, label]) => ({ value, label }))} onChange={setChosen} />
        <TextField label={t('prj.team.pace')} hint={t('prj.team.paceHint')} value={pace} onChange={setPace} />
        {team === null ? null : <Row gap={2}><Button variant="danger" onPress={() => setRemoving(true)}>{t('prj.team.remove')}</Button></Row>}
        <Buttons label={t('prj.save')} disabled={name.trim() === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
