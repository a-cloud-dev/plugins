import { Button, Checkbox, Dialog, IconButton, List, ListItem, Row as Line, Select, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, put, remove, type Choice, type OwnField, type Shelf } from '../generated.ts'
import { SORTS } from './own.ts'
import type { Browsing } from './useShelf.ts'

const LONGEST = 60
const MOST_CHOICES = 50

type Given = { shelf: Shelf; browsing: Browsing; onClose: () => void }

function Choices({ choices, onChange }: { choices: Choice[]; onChange: (choices: Choice[]) => void }) {
  const t = useT()
  const put = (at: number, name: string) => onChange(choices.map((one, n) => (n === at ? { ...one, name } : one)))
  return (
    <Stack gap={2}>
      <Text tone="muted">{t('own.choices')}</Text>
      {choices.map((choice, at) => (
        <Line key={at} gap={2} cross="end">
          <TextField label={`${t('own.choice')} ${at + 1}`} value={choice.name} maxLength={LONGEST} onChange={(name) => put(at, name)} />
          <IconButton icon="close" label={t('remove')} onPress={() => onChange(choices.filter((_, n) => n !== at))} />
        </Line>
      ))}
      {choices.length < MOST_CHOICES ? <Button variant="text" onPress={() => onChange([...choices, { id: 0, name: '' }])}>{t('own.choice.add')}</Button> : null}
      {choices.some(({ id }) => id > 0) ? <Text tone="muted" size="small">{t('own.choice.text')}</Text> : null}
    </Stack>
  )
}

function FieldDialog({ field, browsing, onClose }: { field: OwnField | null; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(field?.name ?? '')
  const [sort, setSort] = useState(field?.sort ?? 'text')
  const [choices, setChoices] = useState<Choice[]>(field?.choices ?? [{ id: 0, name: '' }, { id: 0, name: '' }])
  const [isColumn, setColumn] = useState(field?.is_column ?? true)
  const isReady = name.trim() !== '' && (sort !== 'choice' || choices.some((one) => one.name.trim() !== ''))
  const save = async () => {
    const sent = { name, sort, choices, is_column: isColumn }
    const { act } = browsing
    if (await (field ? act.run('put', put(`/own/${field.id}`), sent) : act.run('post', post('/own'), sent))) onClose()
  }
  return (
    <Dialog title={t(field ? 'own.change' : 'own.add')} open onClose={onClose} confirm={{ label: t('save'), disabled: !isReady }} onConfirm={() => void save()}>
      <Stack gap={3}>
        <TextField label={t('own.name')} value={name} maxLength={LONGEST} onChange={setName} autoFocus />
        <Select label={t('own.sort')} disabled={field !== null} value={sort} options={SORTS.map((value) => ({ value, label: t(`sort.${value}`) }))} onChange={(next) => setSort(SORTS.find((one) => one === next) ?? 'text')} />
        {sort === 'choice' ? <Choices choices={choices} onChange={setChoices} /> : null}
        {sort === 'link' ? <Text tone="muted" size="small">{t('own.link.text')}</Text> : <Checkbox label={t('own.column')} checked={isColumn} onChange={setColumn} />}
      </Stack>
    </Dialog>
  )
}

export function OwnFields({ shelf, browsing, onClose }: Given) {
  const t = useT()
  const [editing, setEditing] = useState<{ field: OwnField | null } | null>(null)
  const [going, setGoing] = useState<OwnField | null>(null)
  const drop = async () => {
    if (going && (await browsing.act.run('delete', remove(`/own/${going.id}`)))) setGoing(null)
  }
  if (editing) return <FieldDialog field={editing.field} browsing={browsing} onClose={() => setEditing(null)} />
  if (going) {
    return (
      <Dialog title={going.name} open onClose={() => setGoing(null)} confirm={{ label: t('delete'), danger: true }} onConfirm={() => void drop()}>
        <Text>{t('own.remove.text')}</Text>
      </Dialog>
    )
  }
  return (
    <Dialog title={t('own')} open onClose={onClose}>
      <Stack gap={3}>
        <Text tone="muted">{t('own.text')}</Text>
        {shelf.fields.length > 0 ? (
          <List label={t('own')}>
            {shelf.fields.map((field) => (
              <ListItem
                key={field.id}
                id={String(field.id)}
                title={field.name}
                description={t(`sort.${field.sort}`)}
                onPress={() => setEditing({ field })}
                actions={[
                  { id: 'change', label: t('own.change'), icon: 'edit' },
                  { id: 'delete', label: t('own.remove'), icon: 'trash' },
                ]}
                onAction={(what) => (what === 'change' ? setEditing({ field }) : setGoing(field))}
              />
            ))}
          </List>
        ) : null}
        <Button onPress={() => setEditing({ field: null })}>{t('own.add')}</Button>
      </Stack>
    </Dialog>
  )
}
