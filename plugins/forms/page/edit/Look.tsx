import { Banner, Button, ColourField, FileField, FilePicker, List, ListItem, Popover, Row, Select, Stack, Text, TextField, TitleField, useState, useT, type Act } from '@a-cloud/ui'
import { Cover, Logo } from '../ask/Filling.tsx'
import { post, put } from '../generated.ts'
import { DESIGNS } from '../shared/designs.ts'
import type { Dress, Head } from '../shared/types.ts'
import type { Desk } from './usePaper.ts'

export const COLOURS = { gray: '#5f6b7a', amber: '#b7791f', indigo: '#4f5bd5', green: '#2f8f5b', blue: '#2b77c0', red: '#c2414b', violet: '#7c4fc4', orange: '#c8642b', teal: '#1f8a8a', pink: '#c04a86' } as const
type Colour = keyof typeof COLOURS

const NAMES: Colour[] = ['gray', 'amber', 'indigo', 'green', 'blue', 'red', 'violet', 'orange', 'teal', 'pink']
const colourOf = (hex: string): Colour | '' => NAMES.find((name) => COLOURS[name] === hex) ?? ''

type Props = { form: number; desk: Desk; act: Act; canEdit: boolean; brand: Dress | null; brands: { id: number; name: string }[] }

export function Look({ form, desk, act, canEdit, brand, brands }: Props) {
  const t = useT()
  const { head } = desk.doc
  const set = (part: Partial<Head>, field = '') => desk.edit({ ...desk.doc, head: { ...head, ...part } }, field)
  const take = async (file: string, part: (picture: number) => Partial<Head>) => {
    const added = await act.ask<{ picture: number }>('post', post(`/forms/${form}/pictures`), {}, { files: [file] })
    if (added) set(part(added.picture))
  }
  const design = async (name: string) => {
    const added = await act.ask<{ picture: number }>('post', post(`/forms/${form}/design`), { design: name })
    if (added) set({ picture: added.picture, position: 50 })
  }
  const takeFile = async (file: number) => {
    const added = await act.ask<{ picture: number }>('post', post(`/forms/${form}/pictures/taken`), { file: String(file) })
    if (added) set({ picture: added.picture, position: 50 })
  }
  const choose = (file: string) => take(file, (picture) => ({ picture, position: 50 }))
  const chooseLogo = (file: string) => take(file, (logo) => ({ logo }))
  const isKnown = brand === null || brands.some(({ id }) => id === brand.id)
  const known = [{ value: '', label: t('brand.none') }, ...brands.map(({ id, name }) => ({ value: String(id), label: name })), ...(isKnown || brand === null ? [] : [{ value: String(brand.id), label: t('brand.other') }])]
  const dress = (id: string) => {
    if (id !== '' && head.colour !== '') set({ colour: '' })
    void act.run('put', put(`/forms/${form}/brand`), { brand: id === '' ? null : Number(id) })
  }
  const tools = canEdit ? { onChoose: (file: { id: string }) => void choose(file.id), onMove: (position: number) => set({ position: Math.round(position) }, 'position'), onRemove: () => set({ picture: null, colour: '' }) } : {}
  const [isPicking, setPicking] = useState(false)
  const [isChoosing, setChoosing] = useState(false)
  const [isTold, setTold] = useState(head.intro !== '')
  const hasCover = head.picture !== null || head.colour !== ''
  return (
    <Stack gap={3}>
      {hasCover ? <Banner {...(head.picture === null ? { colour: head.colour } : { file: `picture-${head.picture}`, position: head.position })} alt="" {...tools} /> : <Cover head={head} brand={brand} />}
      <Logo head={head} brand={brand} />
      <TitleField label={t('form.title')} value={head.title} placeholder={t('form.untitled')} readOnly={!canEdit} onChange={(title) => set({ title: title.slice(0, 200) }, 'title')} />
      {canEdit && isTold ? <TextField label={t('form.intro')} multiline value={head.intro} maxLength={5000} onChange={(intro) => set({ intro }, 'intro')} /> : null}
      {!canEdit && head.intro !== '' ? <Text>{head.intro}</Text> : null}
      {canEdit ? (
        <Row gap={2}>
          {isTold ? null : <Button variant="outlined" onPress={() => setTold(true)}>{t('form.intro.add')}</Button>}
          <Button variant="outlined" expanded={isChoosing} onPress={() => setChoosing(!isChoosing)}>{t('design')}</Button>
          <Popover label={t('look')}>
            <Stack gap={3}>
              {brands.length === 0 && brand === null ? null : <Select label={t('brand')} value={brand === null ? '' : String(brand.id)} options={known} onChange={dress} />}
              <Button variant="text" to="/brands">{t('brand.manage')}</Button>
              <ColourField label={t('look.colour')} value={colourOf(head.colour)} options={NAMES.map((value) => ({ value, label: t(`colour.${value}`) }))} onChange={(name) => set({ colour: COLOURS[name] })} />
              <FileField label={t('look.logo')} accept="image/*" onChange={([file]) => (file ? void chooseLogo(file.id) : undefined)} />
              {head.logo === null ? null : <Button variant="outlined" onPress={() => set({ logo: null })}>{t('look.logo.away')}</Button>}
              <Button variant="outlined" onPress={() => setPicking(true)}>{t('look.files')}</Button>
              <FileField label={t('look.picture')} accept="image/*" onChange={([file]) => (file ? void choose(file.id) : undefined)} />
            </Stack>
          </Popover>
        </Row>
      ) : null}
      {canEdit ? <FilePicker label={t('look.files')} accept={["image/png", "image/jpeg", "image/webp", "image/gif", "image/avif"]} open={isPicking} onClose={() => setPicking(false)} onChoose={({ id }) => void takeFile(Number(id))} /> : null}
      {canEdit && isChoosing ? (
        <List label={t('design')} tiles="row">
          {DESIGNS.map(({ name, signal }) => <ListItem key={name} title={t(`design.${name}`)} leading={[{ kind: 'sign', icon: 'picture', signal }]} onPress={() => void design(name)} />)}
        </List>
      ) : null}
    </Stack>
  )
}
