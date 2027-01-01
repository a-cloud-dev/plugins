import { Button, Callout, Hotkey, IconButton, Row, Stack, Text, useAct, useState, useT } from '@a-cloud/ui'
import { Look } from '../edit/Look.tsx'
import { kindOf, Questions, useKinds, useQuestions } from '../edit/Questions.tsx'
import { usePaper } from '../edit/usePaper.ts'
import { FormHeader } from '../shared/FormHeader.tsx'
import { make } from '../shared/kinds.ts'
import { Frame, type Offer } from '../shared/Frame.tsx'
import type { Dress, FrameData, Rules, Sheets } from '../shared/types.ts'

export type EditData = { frame: FrameData; sheets: Sheets; rules: Rules; brand: Dress | null; brands: { id: number; name: string }[]; answered: boolean }

export function Edit({ frame, sheets, rules, brand, brands, answered }: EditData) {
  const t = useT()
  const act = useAct()
  const desk = usePaper(frame.id, sheets)
  const work = useQuestions(desk)
  const kinds = useKinds()
  const add = (id: string) => {
    const kind = kindOf(id)
    if (kind) work.add(make(kind))
  }
  const [offer, setOffer] = useState<Offer>(null)
  return (
    <Frame title={desk.doc.head.title || t('form.untitled')} at="form" act={act} titled unsaved={desk.state !== 'saved'} offer={offer} {...(frame.edit ? { main: { label: t('question.add'), items: kinds, onChoose: add } } : {})}>
      <FormHeader frame={frame} tab="questions">
        {frame.edit ? <IconButton icon="undo" label={t('undo')} disabled={desk.undo === null} onPress={() => desk.undo?.()} /> : null}
        {frame.edit ? <IconButton icon="redo" label={t('redo')} disabled={desk.redo === null} onPress={() => desk.redo?.()} /> : null}
        <IconButton icon="eye" label={t('preview')} to={`/forms/${frame.id}/look`} />
      </FormHeader>
      <Stack gap={6}>
        {desk.state === 'failed' ? (
          <Callout tone="danger" title={t('save.failed')}>
            <Stack gap={2}>
              <Text>{desk.reason}</Text>
              <Row><Button variant="outlined" onPress={desk.again}>{t('again')}</Button></Row>
            </Stack>
          </Callout>
        ) : null}
        {answered && frame.edit ? <Callout>{t('edit.answered')}</Callout> : null}
        <Look brand={brand} brands={brands} form={frame.id} desk={desk} act={act} canEdit={frame.edit} />
        <Questions form={frame.id} desk={desk} work={work} quiz={rules.quiz} canEdit={frame.edit} onOffer={setOffer} />
        {frame.edit ? <Text tone="muted" size="small">{t(desk.state === 'saving' ? 'save.now' : 'save.done')}</Text> : null}
      </Stack>
      {frame.edit ? <Hotkey keys="mod+z" label={t('undo')} onPress={() => desk.undo?.()} /> : null}
      {frame.edit ? <Hotkey keys="mod+shift+z" label={t('redo')} onPress={() => desk.redo?.()} /> : null}
    </Frame>
  )
}
