const PIECES = /[\p{L}\p{M}\p{N}]+|[^\p{L}\p{M}\p{N}]\p{M}*/gu

export const pieces = (text: string): readonly string[] => text.match(PIECES) ?? []
