export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger'
export type ButtonSize = 'xs' | 'sm' | 'md'

const base =
  'inline-flex items-center justify-center gap-2 rounded-md font-medium transition disabled:cursor-not-allowed disabled:opacity-50'

const variants: Record<ButtonVariant, string> = {
  primary: 'bg-accent text-on-accent hover:opacity-90',
  secondary: 'border border-line text-ink/70 hover:bg-surface-muted hover:text-ink',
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
