import { memo } from 'react'

export const palettes = [
  ['#181827', '#ff975f', '#ffd89c', '#de657d'],
  ['#121e2a', '#7acaff', '#a3f1dc', '#7576f5'],
  ['#211831', '#d296ff', '#ffa391', '#8f81f6'],
  ['#102427', '#70c997', '#ebf5b8', '#3fbfb4'],
] as const

export type Pattern = {
  name: string
  turns: number
  lines: number
  twist: number
  palette: number
  mesh: boolean
}

export const presets: Pattern[] = [
  { name: '日冕', turns: 3, lines: 76, twist: 62, palette: 0, mesh: true },
  { name: '潮汐', turns: 2, lines: 88, twist: 96, palette: 1, mesh: true },
  { name: '星云', turns: 5, lines: 58, twist: 36, palette: 2, mesh: false },
  { name: '竹影', turns: 7, lines: 42, twist: 74, palette: 3, mesh: true },
  { name: '余晖', turns: 4, lines: 64, twist: 105, palette: 0, mesh: false },
  { name: '极夜', turns: 6, lines: 80, twist: 28, palette: 1, mesh: true },
]

// Each curve closes on itself. The thumbnail and exported SVG share the same geometry.
function curve(t: number, { turns, twist }: Pattern) {
  let d = ''
  for (let i = 0; i < 240; i++) {
    const a = i * Math.PI / 120
    const phase = (a + t * twist * Math.PI / 180) * turns
    const r = 233 + 77 * Math.sin(phase) + 49 * Math.cos(a * 2 - t * 3) + 67 * t
    const x = 600 + r * Math.cos(a) * 1.22
    const y = 450 + r * Math.sin(a)
    d += `${i ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`
  }
  return d + 'Z'
}

export const Artwork = memo(function Artwork({ pattern, id, small = false }: {
  pattern: Pattern; id: string; small?: boolean
}) {
  const [base, start, middle, end] = palettes[pattern.palette]
  const count = small ? 18 : pattern.lines
  return (
    <svg xmlns="http://www.w3.org/2000/svg" width="1200" height="900" viewBox="0 0 1200 900" role="img" aria-label={pattern.name}>
      <defs>
        <linearGradient id={id} x2="1" y2="1">
          <stop stopColor={end} />
          <stop offset="0.48" stopColor={middle} />
          <stop offset="1" stopColor={start} />
        </linearGradient>
        <radialGradient id={`${id}-glow`}>
          <stop stopColor={end} stopOpacity=".24" />
          <stop offset="1" stopColor={base} />
        </radialGradient>
      </defs>
      <rect width="1200" height="900" fill={base} />
      <rect width="1200" height="900" fill={`url(#${id}-glow)`} />
      <g fill="none" stroke={`url(#${id})`} strokeWidth={small ? 6 : 1.55}>
        {Array.from({ length: count }, (_, i) => {
          const t = i / (count - 1)
          return <path key={i} d={curve(t, pattern)} opacity={0.32 + 0.64 * t} />
        })}
        {pattern.mesh && <path d={curve(.5, pattern)} transform="rotate(180 600 450)" strokeDasharray="3 8" />}
      </g>
    </svg>
  )
})
