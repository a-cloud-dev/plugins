import { Button, Checkbox, DateField, Form, IconButton, Popover, Row, SearchField, Select, Stack, TextField, useEffect, useState, useT, useVisit } from '@a-cloud/ui'
import { mailPath, placePath, type Where } from '../shared/paths.ts'
import { NOTHING, queryOf, type Asked } from '../shared/query.ts'
import type { Conditions } from '../shared/types.ts'

type Props = { where: Where; focus: number; onFilter: (conditions: Conditions) => void }

const EMPTY: Asked = { ...NOTHING, after: '', before: '', place: '' }
const PLACES = ['', 'anywhere', 'inbox', 'sent', 'spam', 'trash']
const SIZES = ['0', '1', '5', '10', '20']

function Options({ onClose, onFind, onFilter }: { onClose: () => void; onFind: (query: string) => void; onFilter: (conditions: Conditions) => void }) {
  const t = useT()
  const [asked, setAsked] = useState<Asked>(EMPTY)
  const change = (changes: Partial<Asked>) => setAsked({ ...asked, ...changes })
  const query = queryOf(asked)
  const { after: _after, before: _before, place: _place, ...conditions } = asked
  const find = () => (query === '' ? undefined : onFind(query))
  return (
    <Popover label={t('search.options')} onClose={onClose}>
      <Form onSubmit={find}>
        <TextField label={t('from')} value={asked.from} autoFocus onChange={(from) => change({ from })} />
        <TextField label={t('to')} value={asked.to} onChange={(to) => change({ to })} />
        <TextField label={t('subject')} value={asked.subject} onChange={(subject) => change({ subject })} />
        <TextField label={t('search.words')} value={asked.words} onChange={(words) => change({ words })} />
        <TextField label={t('search.without')} value={asked.without} onChange={(without) => change({ without })} />
        <Row gap={2}>
          <DateField label={t('search.after')} value={asked.after} onChange={(after) => change({ after })} />
          <DateField label={t('search.before')} value={asked.before} onChange={(before) => change({ before })} />
        </Row>
        <Row gap={2}>
          <Select label={t('search.place')} value={asked.place} options={PLACES.map((one) => ({ value: one, label: one === '' ? t('search.usual') : t(one === 'anywhere' ? 'search.anywhere' : `place.${one}`) }))} onChange={(place) => change({ place })} />
          <Select label={t('search.larger')} value={String(asked.larger ?? 0)} options={SIZES.map((one) => ({ value: one, label: one === '0' ? t('search.any') : `${one} MB` }))} onChange={(size) => change({ larger: Number(size) || null })} />
        </Row>
        <Checkbox label={t('search.files')} checked={asked.files} onChange={(files) => change({ files })} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={() => onFilter(conditions)}>{t('filter.new')}</Button>
          <Button variant="filled" type="submit" disabled={query === ''}>{t('search')}</Button>
        </Row>
      </Form>
    </Popover>
  )
}

export function SearchBar({ where, focus, onFilter }: Props) {
  const t = useT()
  const visit = useVisit()
  const [text, setText] = useState(where.query)
  const [open, setOpen] = useState(false)
  useEffect(() => setText(where.query), [where.query])
  const find = (query: string) => {
    setOpen(false)
    void visit('get', query.trim() === '' ? placePath(where.place) : mailPath({ place: 'inbox', query: query.trim(), unread: false }))
  }
  return (
    <Stack gap={0}>
      <Row gap={1}>
        <SearchField key={focus} label={t('search')} placeholder={t('search.hint')} value={text} wide autoFocus={focus > 0} onChange={setText} onSubmit={find} />
        <IconButton icon="filter" label={t('search.options')} pressed={open} onPress={() => setOpen(!open)} />
      </Row>
      {open ? <Options onClose={() => setOpen(false)} onFind={find} onFilter={onFilter} /> : null}
    </Stack>
  )
}
