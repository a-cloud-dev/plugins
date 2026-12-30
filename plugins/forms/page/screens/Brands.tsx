import { Access, Banner, Button, Dialog, Empty, FileField, FilePicker, Image, List, ListItem, Row, Stack, Switch, Text, TextField, useAct, useEffect, useFormat, useFound, useState, useT, type Act } from '@a-cloud/ui'
import { get, post, put, remove } from '../generated.ts'
import { PICTURES } from '../shared/designs.ts'
import { Frame } from '../shared/Frame.tsx'

type BrandRow = { id: number; name: string; colour: string; closing: string; logo: boolean; picture: boolean; edit: boolean; share: boolean; mine: boolean; standard: boolean }
type Who = { id: string; name: string; group: boolean }
type Shared = { wide: boolean; team: { who: Who; role: string }[] }
export type BrandsData = { brands: BrandRow[]; administrator: boolean }

const FRESH = { name: '', colour: '', closing: '' }
const isColour = (text: string): boolean => /^#[0-9a-f]{6}$/i.test(text)

function Sharing({ brand }: { brand: number }) {
  const t = useT()
  const { ask, message } = useAct()
  const [shared, setShared] = useState<Shared | null>(null)
  const path = `/brands/${brand}` as const
  const keep = async (asked: Promise<Shared | undefined>) => {
    const answer = await asked
    if (answer) setShared(answer)
  }
  useEffect(() => void keep(ask<Shared>('get', get(`${path}/people`))), [brand])
  const { found, onSearch } = useFound(async (query: string) => {
    const people = await ask<Who[]>('get', `${get('/people')}?q=${encodeURIComponent(query)}`)
    return people && { query, people: people.map(({ id, name, group }) => ({ id, title: name, group })) }
  })
  const give = (id: string, role: string | null) => void keep(ask<Shared>('put', put(`${path}/people`), { id, role }))
  if (shared === null) return <Text tone="muted">{message}</Text>
  return (
    <Stack gap={3}>
      <Switch label={t('brand.wide')} checked={shared.wide} onChange={(wide) => void keep(ask<Shared>('put', put(`${path}/wide`), { wide }))} />
      <Access label={t('brand.people')} roles={[{ value: 'view', label: t('brand.use') }, { value: 'edit', label: t('role.edit') }]} first="view" entries={shared.team.map(({ who, role }) => ({ id: who.id, title: who.name || t('people.gone'), group: who.group, role }))} empty={t('people.team.empty')} {...(found ? { found } : {})} onSearch={onSearch} onAdd={({ id, role }) => give(id, role ?? 'view')} onRole={({ id, role }) => give(id, role)} onRemove={(id) => give(id, null)} />
      {message === '' ? null : <Text tone="danger">{message}</Text>}
    </Stack>
  )
}

function Files({ brand, act }: { brand: BrandRow; act: Act }) {
  const t = useT()
  const [taken, setTaken] = useState(0)
  const [picking, setPicking] = useState<'logo' | 'picture' | null>(null)
  const asked = picking ?? 'logo'
  const send = async (part: 'logo' | 'picture', files: string[]) => {
    if (await act.run('put', put(`/brands/${brand.id}/${part}`), {}, { files })) setTaken(taken + 1)
  }
  const take = (part: 'logo' | 'picture', file: string) => act.run('post', post(`/brands/${brand.id}/${part}/taken`), { file })
  return (
    <Stack gap={3}>
      {(['logo', 'picture'] as const).map((part) => (
        <Stack key={part} gap={2}>
          {brand[part] ? <Image file={`brand-${brand.id}-${part}`} alt={t(`look.${part}`)} /> : null}
          <FileField key={taken} label={t(`look.${part}`)} accept="image/*" onChange={([file]) => (file ? void send(part, [file.id]) : undefined)} />
          <Row gap={2} wrap>
            <Button variant="outlined" onPress={() => setPicking(part)}>{t(`look.${part}.files`)}</Button>
            {brand[part] ? <Button variant="outlined" onPress={() => void send(part, [])}>{t(`look.${part}.away`)}</Button> : null}
          </Row>
        </Stack>
      ))}
      <FilePicker label={t(`look.${asked}.files`)} accept={PICTURES} open={picking !== null} onClose={() => setPicking(null)} onChoose={({ id }) => (picking ? void take(picking, String(id)) : undefined)} />
    </Stack>
  )
}

function Editor({ brand, act, onClose }: { brand: BrandRow | null; act: Act; onClose: () => void }) {
  const t = useT()
  const [draft, setDraft] = useState(brand === null ? FRESH : { name: brand.name, colour: brand.colour, closing: brand.closing })
  const isFine = draft.name.trim() !== '' && (draft.colour === '' || isColour(draft.colour))
  const save = async () => {
    const isKept = await (brand === null ? act.run('post', post('/brands'), draft) : act.run('put', put(`/brands/${brand.id}`), draft))
    if (isKept) onClose()
  }
  return (
    <Dialog title={brand?.name ?? t('brand.new')} open onClose={onClose}>
      <Stack gap={4}>
        <TextField label={t('brand.name')} autoFocus value={draft.name} maxLength={100} onChange={(name) => setDraft({ ...draft, name })} />
        <TextField label={t('brand.colour')} hint={t('brand.colour.hint')} value={draft.colour} maxLength={7} onChange={(colour) => setDraft({ ...draft, colour: colour.trim() })} />
        {isColour(draft.colour) ? <Banner colour={draft.colour} /> : null}
        <TextField label={t('brand.closing')} hint={t('brand.closing.hint')} multiline value={draft.closing} maxLength={1000} onChange={(closing) => setDraft({ ...draft, closing })} />
        {brand === null ? <Text tone="muted">{t('brand.then')}</Text> : <Files brand={brand} act={act} />}
        <Row gap={2}>
          <Button variant="filled" disabled={!isFine} onPress={() => void save()}>{t('save')}</Button>
          <Button variant="outlined" onPress={onClose}>{t('cancel')}</Button>
        </Row>
        {act.message === '' ? null : <Text tone="danger">{act.message}</Text>}
      </Stack>
    </Dialog>
  )
}

type Open = { what: 'new' } | { what: 'edit' | 'share' | 'delete'; id: number } | null

export function Brands({ brands, administrator }: BrandsData) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const [open, setOpen] = useState<Open>(null)
  const close = () => setOpen(null)
  const chosen = open === null || open.what === 'new' ? undefined : brands.find(({ id }) => id === open.id)
  const doing = (id: number) => (what: string) => {
    if (what === 'share' || what === 'delete') setOpen({ what, id })
    if (what === 'standard' || what === 'plain') void act.run('put', put(`/brands/${id}/standard`), { standard: what === 'standard' })
  }
  const actionsOf = ({ share, standard }: BrandRow) => {
    if (!share) return []
    const all = standard ? { id: 'plain', icon: 'undo' as const, label: t('brand.plain') } : { id: 'standard', icon: 'check' as const, label: t('brand.standard') }
    return [{ id: 'share', icon: 'people' as const, label: t('brand.share') }, ...(administrator ? [all] : []), { id: 'delete', icon: 'trash' as const, label: t('delete'), danger: true }]
  }
  const take = async (id: number) => {
    if (await act.run('delete', remove(`/brands/${id}`))) close()
  }
  return (
    <Frame title={t('nav.brands')} at="brands" act={act} main={{ label: t('brand.new'), onPress: () => setOpen({ what: 'new' }) }}>
      {brands.length === 0 ? <Empty title={t('brand.empty')} body={t('brand.empty.body')}><Button variant="filled" onPress={() => setOpen({ what: 'new' })}>{t('brand.new')}</Button></Empty> : (
        <List label={t('nav.brands')}>
          {brands.map((brand) => (
            <ListItem key={brand.id} title={brand.name} description={brand.standard ? t('brand.is_standard') : brand.closing.slice(0, 200)} {...(brand.logo ? { file: `brand-${brand.id}-logo` } : {})} {...(brand.edit ? { onPress: () => setOpen({ what: 'edit', id: brand.id }) } : {})} actions={actionsOf(brand)} onAction={doing(brand.id)} />
          ))}
        </List>
      )}
      {open?.what === 'new' ? <Editor brand={null} act={act} onClose={close} /> : null}
      {open?.what === 'edit' && chosen ? <Editor key={chosen.id} brand={chosen} act={act} onClose={close} /> : null}
      {open?.what === 'share' && chosen ? <Dialog title={chosen.name} open onClose={close}><Sharing brand={chosen.id} /></Dialog> : null}
      {open?.what === 'delete' && chosen ? (
        <Dialog title={fill('form.erase.ask', { title: chosen.name })} open onClose={close}>
          <Stack gap={4}>
            <Text>{t('brand.erase.body')}</Text>
            <Row gap={2}>
              <Button variant="danger" onPress={() => void take(chosen.id)}>{t('form.erase')}</Button>
              <Button variant="outlined" onPress={close}>{t('cancel')}</Button>
            </Row>
          </Stack>
        </Dialog>
      ) : null}
    </Frame>
  )
}
