export const FUNCTIONS = ["SUM", "AVERAGE", "COUNT", "MAX", "MIN", "IF", "IFS", "SUMIF", "SUMIFS", "COUNTIF", "COUNTIFS", "AVERAGEIF", "VLOOKUP", "XLOOKUP", "INDEX", "MATCH", "ROUND", "ROUNDUP", "ABS", "AND", "OR", "NOT", "IFERROR", "CONCAT", "TEXTJOIN", "LEFT", "RIGHT", "MID", "LEN", "TRIM", "UPPER", "LOWER", "TODAY", "NOW", "DATE", "YEAR", "MONTH", "DAY", "PMT", "SUMPRODUCT"] as const

export type FunctionName = (typeof FUNCTIONS)[number]
