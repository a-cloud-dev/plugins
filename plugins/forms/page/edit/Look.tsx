import { Banner, Button, ColourField, FileField, Image, Popover, Row, Stack, Text, TextField, TitleField, useState, useT, type Act } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Head } from '../shared/types.ts'
import type { Desk } from './usePaper.ts'

export const COLOURS = { gray: '#5f6b7a', amber: '#b7791f', indigo: '#4f5bd5', green: '#2f8f5b', blue: '#2b77c0', red: '#c2414b', violet: '#7c4fc4', orange: '#c8642b', teal: '#1f8a8a', pink: '#c04a86' } as const
type Colour = keyof typeof COLOURS

const NAMES: Colour[] = ['gray', 'amber', 'indigo', 'green', 'blue', 'red', 'violet', 'orange', 'teal', 'pink']
const colourOf = (hex: string): Colour | '' => NAMES.find((name) => COLOURS[name] === hex) ?? ''

export function Look({ form, desk, act, canEdit }: { form: number; desk: Desk; act: Act; canEdit: boolean }) {
  const t = useT()
  const { head } = desk.doc
  const set = (part: Partial<Head>, field = '') => desk.edit({ ...desk.doc, head: { ...head, ...part } }, field)
  const take = async (file: string, part: (picture: number) => Partial<Head>) => {
    const added = await act.ask<{ picture: number }>('post', post(`/forms/${form}/pictures`), {}, { files: [file] })
    if (added) set(part(added.picture))
  }
  const choose = (file: string) => take(file, (picture) => ({ picture, position: 50 }))
  const chooseLogo = (file: string) => take(file, (logo) => ({ logo }))
  const tools = canEdit ? { onChoose: (file: { id: string }) => void choose(file.id), onMove: (position: number) => set({ position: Math.round(position) }, 'position'), onRemove: () => set({ picture: null, colour: '' }) } : {}
  const [isTold, setTold] = useState(head.intro !== '')
  const hasCover = head.picture !== null || head.colour !== ''
  return (
    <Stack gap={3}>
      {hasCover ? <Banner {...(head.picture === null ? { colour: head.colour } : { file: `picture-${head.picture}`, position: head.position })} alt="" {...tools} /> : null}
      {head.logo === null ? null : <Row><Image file={`picture-${head.logo}`} alt="" /></Row>}
      <TitleField label={t('form.title')} value={head.title} placeholder={t('form.untitled')} readOnly={!canEdit} onChange={(title) => set({ title: title.slice(0, 200) }, 'title')} />
      {canEdit && isTold ? <TextField label={t('form.intro')} multiline value={head.intro} maxLength={5000} onChange={(intro) => set({ intro }, 'intro')} /> : null}
      {!canEdit && head.intro !== '' ? <Text>{head.intro}</Text> : null}
      {canEdit ? (
        <Row gap={2}>
          {isTold ? null : <Button variant="outlined" onPress={() => setTold(true)}>{t('form.intro.add')}</Button>}
          <Popover label={t('look')}>
            <Stack gap={3}>
              <ColourField label={t('look.colour')} value={colourOf(head.colour)} options={NAMES.map((value) => ({ value, label: t(`colour.${value}`) }))} onChange={(name) => set({ colour: COLOURS[name] })} />
              <FileField label={t('look.logo')} accept="image/*" onChange={([file]) => (file ? void chooseLogo(file.id) : undefined)} />
              {head.logo === null ? null : <Button variant="outlined" onPress={() => set({ logo: null })}>{t('look.logo.away')}</Button>}
              <FileField label={t('look.picture')} accept="image/*" onChange={([file]) => (file ? void choose(file.id) : undefined)} />
            </Stack>
          </Popover>
        </Row>
      ) : null}
    </Stack>
  )
}
