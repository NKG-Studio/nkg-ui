import { useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Download, Layers, RotateCcw, SlidersHorizontal, X } from 'lucide-react'
import { Button, Dialog, NavItem, Panel, Search, Slider, Switch } from '../ui'
import { Artwork, palettes, presets, type Pattern } from './art'
import './app.css'

function App() {
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)
  const [items, setItems] = useState(presets)
  const [exporting, setExporting] = useState(false)
  const canvas = useRef<HTMLDivElement>(null)
  const current = items[active]
  const keyword = query.trim()
  const matches = presets.filter(p => p.name.includes(keyword))

  function change(patch: Partial<Pattern>) {
    setItems(previous => previous.map((item, i) => i === active ? { ...item, ...patch } : item))
  }

  function download() {
    const svg = canvas.current!.querySelector('svg')!
    const blob = new Blob([new XMLSerializer().serializeToString(svg)], { type: 'image/svg+xml' })
    const link = document.createElement('a')
    link.download = current.name + '.svg'
    link.href = URL.createObjectURL(blob)
    link.click()
    setTimeout(() => URL.revokeObjectURL(link.href), 1000)
    setExporting(false)
  }

  return (
    <main className="workspace">
      <Panel className="topbar">
        <img src="./nk.webp" width="30" height="30" alt="NKG Studio" />
        <strong>图形工坊</strong>
        <span className="path">/　{current.name}.svg</span>
        <Button variant="primary" onClick={() => setExporting(true)}><Download />导出 SVG</Button>
      </Panel>
      <Panel className="presets">
        <h2><Layers />预设 <small>{matches.length}</small></h2>
        <Search aria-label="搜索预设" placeholder="搜索预设" value={query} onChange={e => setQuery(e.target.value)} />
        <nav aria-label="图形预设">
          {matches.map(p => {
            const i = presets.indexOf(p)
            return <NavItem key={p.name} active={active === i} onClick={() => setActive(i)}>
              <Artwork pattern={p} id={`preset-${i}`} small />{p.name}
            </NavItem>
          })}
          {!matches.length && <Button variant="ghost" onClick={() => setQuery('')}><X />清空搜索</Button>}
        </nav>
      </Panel>
      <div className="stage" ref={canvas}>
        <Artwork pattern={current} id="art" />
      </div>
      <Panel className="inspector">
        <h2><SlidersHorizontal />参数
          <Button variant="ghost" aria-label="还原预设" title="还原预设" onClick={() => change(presets[active])}><RotateCcw /></Button>
        </h2>
        <Slider label="波峰" min={2} max={9} value={current.turns} onChange={turns => change({ turns })} />
        <Slider label="线条" min={12} max={120} value={current.lines} onChange={lines => change({ lines })} />
        <Slider label="扭转" min={0} max={120} value={current.twist} unit="°" onChange={twist => change({ twist })} />
        <Switch label="辅助虚线" checked={current.mesh} onChange={mesh => change({ mesh })} />
        <fieldset>
          <legend>配色</legend>
          {palettes.map((colors, i) => <button key={colors[0]} aria-label={['暖橙', '冰蓝', '藤紫', '薄荷'][i]}
            aria-pressed={current.palette === i} className="swatch" onClick={() => change({ palette: i })}
            style={{ backgroundImage: `linear-gradient(120deg, ${colors.slice(1).join(',')})` }} />)}
        </fieldset>
      </Panel>
      <Dialog title="导出图形" open={exporting} onClose={() => setExporting(false)}>
        <div className="export-info"><span>{current.name}.svg</span><small>1200 × 900</small></div>
        <div className="actions">
          <Button onClick={() => setExporting(false)}>取消</Button>
          <Button variant="primary" onClick={download}><Download />下载</Button>
        </div>
      </Dialog>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<App />)
