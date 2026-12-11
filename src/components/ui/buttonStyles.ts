export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger'
export type ButtonSize = 'xs' | 'sm' | 'md'

// 动效只解释状态变化：按压、悬停、焦点，不做持续动画。
const base = [
  'inline-flex items-center justify-center gap-2 rounded-md font-medium transition',
  'duration-[var(--duration-base)] ease-[var(--ease-out)]',
  'active:scale-[0.98] disabled:active:scale-100',
  'focus-visible:shadow-[var(--shadow-focus)]',
  'disabled:cursor-not-allowed disabled:opacity-50',
].join(' ')

const variants: Record<ButtonVariant, string> = {
  primary: 'ui-btn-primary bg-accent text-on-accent hover:opacity-90',
  secondary:
    'border border-line text-ink/70 hover:border-accent/50 hover:bg-surface-muted hover:text-ink',
  ghost: 'text-ink/60 hover:bg-surface-muted hover:text-ink',
  danger: 'border border-danger-border text-danger hover:bg-danger-soft',
}

const sizes: Record<ButtonSize, string> = {
  xs: 'px-2 py-1 text-sm',
  sm: 'px-3 py-1.5 text-xs',
  md: 'px-4 py-2 text-sm',
}

export function buttonVariants(
  variant: ButtonVariant = 'primary',
  size: ButtonSize = 'md',
): string {
  return [base, variants[variant], sizes[size]].join(' ')
}
