import { useWords } from '../../core/words.ts'
import { useFrame, useHost, useSession } from '../host.ts'
import { Thumb } from '../Thumb.tsx'

export function Thumbs() {
  const host = useHost()
  const say = useWords()
  const at = useFrame((frame) => frame.page)
  const pages = useSession((state) => state.view.pages)
  return (
    <ol className="thumbs">
      {pages.map((sheet, page) => (
        <li key={page}>
          <button type="button" aria-current={at === page ? 'page' : undefined} aria-label={say([`Go to page ${page + 1}`, `Zu Seite ${page + 1}`])} onClick={() => host.go({ page })}>
            <Thumb page={page} width={132} />
            <span>{sheet.label ?? page + 1}</span>
          </button>
        </li>
      ))}
    </ol>
  )
}
