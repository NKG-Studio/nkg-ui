import { useEffect, useId, useRef, type ComponentProps, type CSSProperties, type ReactNode } from 'react'
import { Search as SearchIcon, X } from 'lucide-react'
import './tokens.css'
import './components.css'

type ButtonProps = ComponentProps<'button'> & {
  variant?: 'primary' | 'ghost' | 'default'
}

export function Button({ variant = 'default', type = 'button', className = '', ...props }: ButtonProps) {
  return <button type={type} className={`nkg-button nkg-button-${variant} ${className}`} {...props} />
}

export function Panel({ className = '', ...props }: ComponentProps<'div'>) {
  return <div className={`nkg-panel ${className}`} {...props} />
}

export function Search({ className = '', ...props }: ComponentProps<'input'>) {
  return (
    <span className="nkg-search">
      <SearchIcon size={14} aria-hidden="true" />
      <input aria-label="搜索" {...props} type="search" className={`nkg-search-input ${className}`} />
    </span>
  )
}

type SliderProps = {
  label: string
  value: number
  min: number
  max: number
  step?: number
  onChange: (value: number) => void
  unit?: string
}

export function Slider({ label, value, min, max, step, onChange, unit = '' }: SliderProps) {
  const progress = max > min ? (value - min) / (max - min) : 0
  return (
    <label className="nkg-slider">
      <span>{label}</span>
      <span className="nkg-slider-value" aria-hidden="true">{value}{unit}</span>
      <input
        className="nkg-range"
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        aria-valuetext={unit ? `${value}${unit}` : undefined}
        style={{ '--nkg-progress': progress } as CSSProperties}
        onChange={event => onChange(event.currentTarget.valueAsNumber)}
      />
    </label>
  )
}

type SwitchProps = {
  label: string
  checked: boolean
  onChange: (checked: boolean) => void
}

export function Switch({ label, checked, onChange }: SwitchProps) {
  return (
    <label className="nkg-switch">
      {label}
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        onChange={event => onChange(event.currentTarget.checked)}
      />
    </label>
  )
}

type DialogProps = {
  open: boolean
  title: string
  onClose: () => void
  children: ReactNode
}

export function Dialog({ open, title, onClose, children }: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null)
  const titleId = useId()
  useEffect(() => {
    if (!open) return
    const dialog = ref.current!
    dialog.showModal()
    return () => dialog.close()
  }, [open])

  return (
    <dialog
      ref={ref}
      className="nkg-dialog"
      aria-labelledby={titleId}
      onClose={event => {
        // Ignore cleanup events after a controlled close or a StrictMode reopen.
        if (open && !event.currentTarget.open) onClose()
      }}
    >
      <header className="nkg-dialog-header">
        <h2 id={titleId}>{title}</h2>
        <Button variant="ghost" aria-label="关闭" onClick={() => ref.current?.close()}>
          <X size={16} aria-hidden="true" />
        </Button>
      </header>
      {children}
    </dialog>
  )
}

type NavItemProps = ComponentProps<'button'> & { active?: boolean }

export function NavItem({ active, className = '', ...props }: NavItemProps) {
  return (
    <Button
      variant="ghost"
      className={`nkg-nav-item ${className}`}
      aria-current={active ? 'page' : undefined}
      {...props}
    />
  )
}
