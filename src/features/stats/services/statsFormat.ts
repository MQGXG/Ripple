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
