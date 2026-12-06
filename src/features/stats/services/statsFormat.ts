export function formatReadingDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds <= 0) return '0 分钟'

  if (seconds < 60) return `${Math.floor(seconds)} 秒`

  const minutes = Math.floor(seconds / 60)

  if (minutes < 60) return `${minutes} 分钟`

  const hours = Math.floor(minutes / 60)
  const rest = minutes % 60
  return rest > 0 ? `${hours} 小时 ${rest} 分` : `${hours} 小时`
}

export function formatStatsDate(date: string): string {
  const [, month, day] = date.split('-')
  return `${month}-${day}`
}

export function statsWeekdayLabel(date: string): string {
  const value = new Date(`${date}T00:00:00`)
  return ['日', '一', '二', '三', '四', '五', '六'][value.getDay()] ?? ''
}

export function formatStatsPercent(value: number): string {
  return `${Math.round(Math.min(1, Math.max(0, value)) * 100)}%`
}

export function dateKey(date: Date): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

export function parseDateKey(value: string): Date {
  const [year, month, day] = value.split('-').map(Number)
  return new Date(year ?? 1970, (month ?? 1) - 1, day ?? 1)
}

export function addDays(date: Date, days: number): Date {
  const next = new Date(date)
  next.setDate(next.getDate() + days)
  return next
}

export function formatReadingSpeed(charactersPerMinute: number): string {
  if (!Number.isFinite(charactersPerMinute) || charactersPerMinute <= 0) return '—'
  return `${Math.round(charactersPerMinute).toLocaleString()} 字/分钟`
}

export function formatNumber(value: number): string {
  if (!Number.isFinite(value)) return '0'
  return Math.round(value).toLocaleString()
}
