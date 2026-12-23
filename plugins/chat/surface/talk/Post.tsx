import type { Line } from '../../page/shared/feed.ts'
import { namesOf } from '../../page/shared/notices.ts'
import { useLink } from './context.ts'
import { Face } from './Face.tsx'
import { Icon } from './icons.tsx'
import { Message, type Around } from './Message.tsx'

export function Post({ line, around }: { line: Line; around: Around }) {
  const { data, t } = useLink()
  const { message } = line
  const names = data.answers.find((one) => one.root === message.id)?.names ?? []
  const open = () => around.onThread(message.id)
  const isOpen = data.thread?.root === message.id
  const told = t(message.replies === 1 ? 'post.one' : 'post.many').replace('{count}', String(message.replies))
  return (
    <div className={`post${isOpen ? ' open' : ''}`}>
      <Message line={line} around={around} />
      {message.replies === 0 && !data.canSend ? null : (
        <div className="answers">
          {message.replies === 0 ? null : (
            <button type="button" className="folded" onClick={open}>
              <span className="heap" aria-hidden="true">{names.slice(0, 3).map((name) => <Face key={name} name={name} small />)}</span>
              {names.length === 0 ? told : `${told} ${t('post.from')} ${namesOf(names, t('and'), t('post.others'))}`}
            </button>
          )}
          {data.canSend ? <button type="button" className="reply" onClick={open}><Icon name="answer" /> {t('post.reply')}</button> : null}
        </div>
      )}
    </div>
  )
}
