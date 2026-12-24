import { AppHeader, Button, Empty, List, ListItem, Row, Section, Spacer, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { fill, month, named, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type FrameData } from '../shared/types.ts'

type Post = { id: number; title: string; emoji: string; excerpt: string; author: string; posted_at: string | null; comments: number; is_new: boolean }
export type BlogData = { frame: FrameData; drafts: Post[]; posts: Post[]; older: number; has_more: boolean }

function PostRow({ post }: { post: Post }) {
  const t = useT()
  const time = post.posted_at === null ? '' : when(t, post.posted_at)
  return (
    <ListItem
      title={named(post.emoji, post.title || t('untitled'))}
      description={[post.author, post.excerpt].filter(Boolean).join(' · ')}
      meta={time || undefined}
      oneLine
      strong={post.is_new}
      to={post.posted_at === null ? `/pages/${post.id}/edit` : `/pages/${post.id}`}
      leading={[{ kind: 'avatar', name: post.author }]}
      trailing={[
        ...(post.is_new ? [{ kind: 'chip' as const, label: t('blog.new'), signal: 'green' as const, hideOnNarrow: true }] : []),
        ...(post.comments > 0 ? [{ kind: 'text' as const, text: fill(t(post.comments === 1 ? 'blog.comment' : 'blog.comments'), { n: post.comments }), hideOnNarrow: true }] : []),
      ]}
    />
  )
}

function byMonth(posts: Post[], name: (post: Post) => string): [string, Post[]][] {
  const months = new Map<string, Post[]>()
  for (const post of posts) months.set(name(post), [...(months.get(name(post)) ?? []), post])
  return [...months]
}

export function Blog({ frame, drafts, posts, older, has_more }: BlogData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { space } = frame
  if (!space) return null
  const writable = reaches(space.role, 'edit') && !space.archived
  const write = () => void act.run('post', '/pages', { space: space.id, title: '', template: '', post: true })
  const turn = (to: number) => void visit('get', `/spaces/${space.key}/blog${to === 0 ? '' : `?older=${to}`}`)
  return (
    <Frame title={`${t('blog')} · ${space.name}`} frame={frame} at="blog" act={act} readable>
      <AppHeader title={t('blog')}>
        <Spacer />
        {writable ? (
          <Button variant="filled" disabled={act.busy} onPress={write}>
            {t('blog.write')}
          </Button>
        ) : null}
      </AppHeader>
      {writable && drafts.length > 0 && older === 0 ? (
        <Section title={t('blog.drafts')}>
          <List label={t('blog.drafts')}>
            {drafts.map((post) => (
              <PostRow key={post.id} post={post} />
            ))}
          </List>
        </Section>
      ) : null}
      {posts.length === 0 ? <Empty icon="note" title={t('blog.empty')} body={t('blog.empty.body')} /> : null}
      {byMonth(posts, (post) => month(t, post.posted_at ?? '')).map(([name, some]) => (
        <Section key={name} title={name}>
          <List label={name}>
            {some.map((post) => (
              <PostRow key={post.id} post={post} />
            ))}
          </List>
        </Section>
      ))}
      <Row gap={2}>
        {older > 0 ? <Button onPress={() => turn(older - 1)}>{t('blog.newer')}</Button> : null}
        {has_more ? <Button onPress={() => turn(older + 1)}>{t('blog.older')}</Button> : null}
      </Row>
    </Frame>
  )
}
