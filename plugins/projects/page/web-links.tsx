import { Button, Callout, Dialog, Form, IconButton, List, Row, Stack, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { ListItem } from './fitting.tsx'
import { post, put, remove } from './generated.ts'
import { useText } from './model.ts'
import type { WebLink } from './types.ts'

type Place = { issue: number } | { version: number } | { project: number }

const LONGEST_TITLE = 200
const LONGEST_ADDRESS = 2000

type FormProps = { place: Place; link?: WebLink | undefined; back: string; onDone: () => void }

export function WebLinkForm({ place, link, back, onDone }: FormProps) {
  const t = useText()
  const { act, error } = useAct()
  const [url, setUrl] = useState(link?.url ?? '')
  const [title, setTitle] = useState(link?.title ?? '')
  const [count, setCount] = useState(0)
  const submit = async () => {
    const written = { title: title.trim(), url: /^[a-z]+:/i.test(url.trim()) ? url.trim() : `https://${url.trim()}` }
    if (!(await (link ? act('put', put(`/weblinks/${link.id}`), { link: written, back }) : act('post', post('/weblinks'), { place, link: written, back })))) return
    setUrl('')
    setTitle('')
    setCount(count + 1)
    onDone()
  }
  return (
    <Form error={error} onSubmit={() => void submit()}>
      <TextField key={`url-${count}`} label={t('prj.web.address')} placeholder="https://" autoFocus={count > 0} maxLength={LONGEST_ADDRESS} value={url} onChange={setUrl} />
      <TextField key={`title-${count}`} label={t('prj.web.title')} maxLength={LONGEST_TITLE} value={title} onChange={setTitle} />
      <Button type="submit" variant="filled" disabled={url.trim() === ''}>{t(link ? 'prj.save' : 'prj.add')}</Button>
    </Form>
  )
}

type WebLinksProps = { label: string; links: WebLink[]; mayEdit: boolean; back: string; onEdit?: (link: WebLink) => void }

export function WebLinkRows({ label, links, mayEdit, back, onEdit }: WebLinksProps) {
  const t = useText()
  const { act, error } = useAct()
  const actions = (link: WebLink) => [
    ...(onEdit ? [{ id: 'edit', icon: 'edit' as const, label: `${t('prj.web.edit')}: ${link.title}` }] : []),
    { id: 'remove', icon: 'close' as const, label: `${t('prj.link.remove')}: ${link.title}` },
  ]
  const choose = (link: WebLink, id: string) => (id === 'edit' ? onEdit?.(link) : void act('delete', remove(`/weblinks/${link.id}`), { back }))
  return (
    <>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      <List label={label}>
        {links.map((link) => <ListItem key={link.id} title={link.title} leading={[{ kind: 'icon', icon: 'link', label: t('prj.link.web') }]} to={link.url as `https://${string}`} {...(mayEdit ? { actions: actions(link), onAction: (id: string) => choose(link, id) } : {})} />)}
      </List>
    </>
  )
}

type DialogProps = { title: string; place: Place; links: WebLink[]; mayEdit?: boolean; back: string; onClose: () => void }

export function WebLinkDialog({ title, place, links, mayEdit = true, back, onClose }: DialogProps) {
  const t = useText()
  const [editing, setEditing] = useState<WebLink | undefined>(undefined)
  const current = links.find((link) => link.id === editing?.id)
  return (
    <Dialog title={title} open onClose={onClose}>
      <Stack gap={3}>
        {links.length === 0 ? null : <WebLinkRows label={title} links={links} mayEdit={mayEdit} back={back} onEdit={setEditing} />}
        {mayEdit ? <WebLinkForm key={current?.id ?? 'new'} place={place} link={current} back={back} onDone={() => setEditing(undefined)} /> : null}
        {current ? <Row><IconButton icon="close" label={t('prj.cancel')} onPress={() => setEditing(undefined)} /></Row> : null}
      </Stack>
    </Dialog>
  )
}
