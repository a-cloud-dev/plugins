import { avatarLook } from '@a-cloud/ui/surface'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { Session } from '../tools/session.ts'

const MOST = 5

export function People({ session }: { session: Session }) {
  const say = useWords()
  const all = useStore(session.room.members.store, ({ all: there }) => there)
  const following = useStore(session.extra, (extra) => extra.following)
  const mine = all.find(({ key }) => key === session.room.key)?.person
  const others = all.filter(({ person, key }, at) => key !== session.room.key && person !== mine && all.findIndex((one) => one.person === person) === at)
  if (others.length === 0) return null
  const name = others.find(({ key }) => key === following)?.name
  return (
    <div className="people" role="group" aria-label={say(['On this board now', 'Jetzt auf diesem Board'])}>
      {others.slice(0, MOST).map((member) => {
        const look = avatarLook(member.name)
        const isFollowed = member.key === following
        const label = isFollowed ? say([`Stop following ${member.name}`, `${member.name} nicht mehr folgen`]) : say([`Follow ${member.name}`, `${member.name} folgen`])
        return (
          <button key={member.key} type="button" className="face" aria-label={label} title={label} aria-pressed={isFollowed} style={{ background: look.background, color: look.color }} onClick={() => session.follow(isFollowed ? null : member.key)}>
            {look.initials}
          </button>
        )
      })}
      {others.length > MOST ? (
        <span className="face rest" title={others.slice(MOST).map((member) => member.name).join(', ')}>
          +{others.length - MOST}
        </span>
      ) : null}
      {name ? (
        <button type="button" className="ac-button following" onClick={() => session.follow(null)}>
          {say([`You follow ${name}. Stop`, `Du folgst ${name}. Beenden`])}
        </button>
      ) : null}
    </div>
  )
}
