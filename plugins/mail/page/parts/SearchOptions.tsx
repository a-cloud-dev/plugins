import { Button, Checkbox, DateField, Dialog, Form, Row, Select, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { askedOf, PLACES, queryOf, SIZES, type Asked } from '../shared/query.ts'
import type { Conditions } from '../shared/types.ts'

export function SearchOptions({ start, isWhole: isStartedWhole, onClose, onFind, onFilter }: { start: string; isWhole: boolean; onClose: () => void; onFind: (query: string) => void; onFilter: (conditions: Conditions) => void }) {
  const t = useT()
  const [asked, setAsked] = useState<Asked>(() => askedOf(start))
  const [isWhole, setWhole] = useState(isStartedWhole || asked.without !== '' || asked.after !== '' || asked.before !== '' || asked.place !== '' || asked.larger !== null || asked.files)
  const change = (changes: Partial<Asked>) => setAsked({ ...asked, ...changes })
  const query = queryOf(asked)
  const { after: _after, before: _before, place: _place, ...conditions } = asked
  const find = () => (query === '' ? undefined : onFind(query))
  return (
    <Dialog title={t('search.options')} open onClose={onClose}>
      <Form onSubmit={find}>
        <TextField label={t('from')} value={asked.from} onChange={(from) => change({ from })} />
        <TextField label={t('to')} value={asked.to} onChange={(to) => change({ to })} />
        <TextField label={t('subject')} value={asked.subject} onChange={(subject) => change({ subject })} />
        <TextField label={t('search.words')} value={asked.words} onChange={(words) => change({ words })} />
        {isWhole ? (
          <>
            <TextField label={t('search.without')} value={asked.without} onChange={(without) => change({ without })} />
            <Stack columns={2} gap={2}>
              <DateField label={t('search.after')} value={asked.after} onChange={(after) => change({ after })} />
              <DateField label={t('search.before')} value={asked.before} onChange={(before) => change({ before })} />
            </Stack>
            <Stack columns={2} gap={2}>
              <Select label={t('search.place')} value={asked.place} options={['', ...PLACES].map((one) => ({ value: one, label: one === '' ? t('search.usual') : t(one === 'anywhere' ? 'search.anywhere' : `place.${one}`) }))} onChange={(place) => change({ place })} />
              <Select label={t('search.larger')} value={String(asked.larger ?? 0)} options={[0, ...SIZES].map((one) => ({ value: String(one), label: one === 0 ? t('search.any') : `${one} MB` }))} onChange={(size) => change({ larger: Number(size) || null })} />
            </Stack>
            <Checkbox label={t('search.files')} checked={asked.files} onChange={(files) => change({ files })} />
          </>
        ) : null}
        {asked.after !== '' || asked.before !== '' || asked.place !== '' ? <Text tone="muted" size="small">{t('filter.less')}</Text> : null}
        <Row align={isWhole ? 'end' : 'between'}>
          {isWhole ? null : <Button variant="text" onPress={() => setWhole(true)}>{t('more')}</Button>}
          <Row gap={2}>
            <Button variant="text" onPress={() => onFilter(conditions)}>{t('filter.new')}</Button>
            <Button variant="filled" type="submit" disabled={query === ''}>{t('search')}</Button>
          </Row>
        </Row>
      </Form>
    </Dialog>
  )
}
