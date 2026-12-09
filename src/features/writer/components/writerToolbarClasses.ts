/** 富文本格式按钮与撤销 / 重做共用同一套视觉样式，避免两个组件各写一份后漂移。 */
export function formatButtonClass(isActive: boolean): string {
  return [
    'flex h-8 min-w-8 shrink-0 items-center justify-center rounded-md px-1.5 text-[13px] font-medium transition',
    'focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/40',
    'disabled:cursor-not-allowed disabled:opacity-40',
    isActive ? 'bg-accent/12 text-accent' : 'text-ink/60 hover:bg-surface-muted hover:text-ink',
  ].join(' ')
}
