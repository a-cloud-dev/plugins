import { useLink } from './context.ts'

export function Welcome() {
  const { t, tell } = useLink()
  return (
    <div className="welcome">
      <h2>{t('welcome.title')}</h2>
      <p>{t('welcome.about')}</p>
      <div>
        <button type="button" className="button strong" onClick={() => tell('key', 'message')}>{t('message.new')}</button>
        <button type="button" className="button" onClick={() => tell('key', 'team')}>{t('team.new')}</button>
      </div>
    </div>
  )
}
