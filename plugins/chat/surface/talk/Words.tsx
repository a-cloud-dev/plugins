import { memo } from 'react'
import { withEmoji } from '../../page/shared/emoji.ts'
import { useLink } from './context.ts'
import { blocksOf, isOnlyEmoji, type Block, type Part } from './markup.ts'

const TAGS = { bold: 'strong', italic: 'em', strike: 's', code: 'code' } as const

function Address({ address }: { address: string }) {
  const { tell } = useLink()
  const open = () => tell('link', address)
  return (
    <a
      href={address}
      onClick={(event) => {
        event.preventDefault()
        open()
      }}
    >
      {address.replace(/^https?:\/\//, '')}
    </a>
  )
}

function Parts({ parts, me }: { parts: Part[]; me: string }) {
  return parts.map((part, at) => {
    if (part.kind === 'text') return part.text
    if (part.kind === 'mention') return <span key={at} className={`mention${part.name === me || part.name === 'channel' || part.name === 'here' || part.name === 'everyone' ? ' mine' : ''}`}>@{part.name}</span>
    if (part.kind === 'link') return <Address key={at} address={part.address} />
    const Tag = TAGS[part.style]
    return <Tag key={at}><Parts parts={part.parts} me={me} /></Tag>
  })
}

function Drawn({ block, me }: { block: Block; me: string }) {
  if (block.kind === 'code') return <pre tabIndex={0}>{block.text}</pre>
  const rows = block.rows.map((parts, at) => <Parts key={at} parts={parts} me={me} />)
  if (block.kind === 'bullet') return <ul>{rows.map((row, at) => <li key={at}>{row}</li>)}</ul>
  if (block.kind === 'number') return <ol>{rows.map((row, at) => <li key={at}>{row}</li>)}</ol>
  const lines = rows.map((row, at) => <span key={at} className="line">{row}</span>)
  return block.kind === 'quote' ? <blockquote>{lines}</blockquote> : <p>{lines}</p>
}

export const Words = memo(function Words({ text: said, people, me }: { text: string; people: readonly string[]; me: string }) {
  const text = withEmoji(said)
  if (isOnlyEmoji(text)) return <p className="large">{text}</p>
  return blocksOf(text, people).map((block, at) => <Drawn key={at} block={block} me={me} />)
})
