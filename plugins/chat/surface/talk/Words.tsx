import { memo } from 'react'
import { withEmoji } from '../../page/shared/emoji.ts'
import { listingOf } from '../../page/shared/languages.ts'
import { tokensOf } from './coloured.ts'
import { useOpen } from './context.ts'
import { blocksOf, FOR_ALL, isOnlyEmoji, type Block, type Part } from './markup.ts'

type Tag = { name: string; mine: boolean }
const TAGS = { bold: 'strong', italic: 'em', strike: 's', code: 'code' } as const

function Address({ address }: { address: string }) {
  const open = useOpen()
  return (
    <a
      href={address}
      onClick={(event) => {
        event.preventDefault()
        open(address)
      }}
    >
      {address.replace(/^https?:\/\//, '')}
    </a>
  )
}

function Listed({ text }: { text: string }) {
  const { language, family, code } = listingOf(text)
  return (
    <pre tabIndex={0} data-language={language || undefined}>
      {tokensOf(code, family).map(({ kind, text: said }, at) => (kind === 'plain' ? said : <span key={at} className={`is-${kind}`}>{said}</span>))}
    </pre>
  )
}

function Parts({ parts, mine }: { parts: Part[]; mine: readonly string[] }) {
  return parts.map((part, at) => {
    if (part.kind === 'text') return part.text
    if (part.kind === 'mention') return <span key={at} className={`mention${mine.includes(part.name) ? ' mine' : ''}`}>@{part.name}</span>
    if (part.kind === 'link') return <Address key={at} address={part.address} />
    const Tag = TAGS[part.style]
    return <Tag key={at}><Parts parts={part.parts} mine={mine} /></Tag>
  })
}

function Drawn({ block, mine }: { block: Block; mine: readonly string[] }) {
  if (block.kind === 'code') return <Listed text={block.text} />
  const rows = block.rows.map((parts, at) => <Parts key={at} parts={parts} mine={mine} />)
  if (block.kind === 'bullet') return <ul>{rows.map((row, at) => <li key={at}>{row}</li>)}</ul>
  if (block.kind === 'number') return <ol>{rows.map((row, at) => <li key={at}>{row}</li>)}</ol>
  const lines = rows.map((row, at) => <span key={at} className="line">{row}</span>)
  return block.kind === 'quote' ? <blockquote>{lines}</blockquote> : <p>{lines}</p>
}

export const Words = memo(function Words({ text: said, people, tags, me }: { text: string; people: readonly string[]; tags: readonly Tag[]; me: string }) {
  const text = withEmoji(said)
  if (isOnlyEmoji(text)) return <p className="large">{text}</p>
  const names = tags.length === 0 ? people : [...people, ...tags.map((tag) => tag.name)]
  const mine = [me, ...FOR_ALL, ...tags.filter((tag) => tag.mine).map((tag) => tag.name)]
  return blocksOf(text, names).map((block, at) => <Drawn key={at} block={block} mine={mine} />)
})
