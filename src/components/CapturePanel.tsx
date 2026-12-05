import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import {
  Activity,
  ArrowDownLeft,
  ArrowUpRight,
  Check,
  Copy,
  Download,
  Pause,
  Play,
  Search,
  Trash2,
  X,
} from 'lucide-react'
import type { DeviceController } from '../lib/device'
import { useI18n } from '../lib/i18n'
import { hexDump } from '../lib/protocol'
import type { PacketDirection, PacketLogEntry, PacketTransport } from '../lib/types'

export interface CapturePanelProps {
  controller: DeviceController
  className?: string
}

type DirectionFilter = 'all' | PacketDirection
type TransportFilter = 'all' | PacketTransport

interface HexRow {
  offset: string
  bytes: { hex: string; zero: boolean }[]
  ascii: string
}

const BYTES_PER_ROW = 16
const PREVIEW_BYTES = 24

function formatTimestamp(ts: number): string {
  const d = new Date(ts)
  const hh = String(d.getHours()).padStart(2, '0')
  const mm = String(d.getMinutes()).padStart(2, '0')
  const ss = String(d.getSeconds()).padStart(2, '0')
  const ms = String(d.getMilliseconds()).padStart(3, '0')
  return `${hh}:${mm}:${ss}.${ms}`
}

function formatHexByte(n: number): string {
  return n.toString(16).toUpperCase().padStart(2, '0')
}

function buildHexRows(data: Uint8Array): HexRow[] {
  const rows: HexRow[] = []
  for (let off = 0; off < data.length; off += BYTES_PER_ROW) {
    const slice = data.subarray(off, off + BYTES_PER_ROW)
    const bytes: { hex: string; zero: boolean }[] = []
    let ascii = ''
    for (let i = 0; i < slice.length; i++) {
      const b = slice[i]
      bytes.push({ hex: formatHexByte(b), zero: b === 0 })
      ascii += b >= 0x20 && b <= 0x7e ? String.fromCharCode(b) : '.'
    }
    rows.push({
      offset: off.toString(16).toUpperCase().padStart(4, '0'),
      bytes,
      ascii,
    })
  }
  return rows
}

function formatPreviewHex(data: Uint8Array): string {
  if (data.length <= PREVIEW_BYTES) return hexDump(data)
  return `${hexDump(data.subarray(0, PREVIEW_BYTES))} … (+${data.length - PREVIEW_BYTES})`
}

function describeFrameBytes(entry: PacketLogEntry): string {
  const d = entry.data
  if (d.length === 0) return 'empty (0 B)'
  const parts = [`b[0]=0x${formatHexByte(d[0])}`]
  if (d.length >= 2) parts.push(`b[1]=0x${formatHexByte(d[1])}`)
  if (d.length >= 4) {
    parts.push(`b[2..3]=${formatHexByte(d[2])} ${formatHexByte(d[3])}`)
  }
  if (d.length >= 8 && ((entry.reportId === 0 && d[0] === 0x04) || entry.reportId === 0x04)) {
    const base = entry.reportId === 0x04 ? -1 : 0
    const cmd = d[base + 3]
    const len = d[base + 4]
    const off = d[base + 5] | (d[base + 6] << 8)
    parts.push(`EVision cmd=0x${formatHexByte(cmd)} len=${len} off=0x${off.toString(16).toUpperCase().padStart(4, '0')}`)
  } else if (d.length >= 8 && entry.reportId === 0 && (d[0] === 0xaa || d[0] === 0x55)) {
    const addr = d[3] | (d[4] << 8)
    parts.push(
      `HFD ${d[0] === 0xaa ? 'OUT' : 'IN'} cmd=0x${formatHexByte(d[1])} len=${d[2]} addr=0x${addr.toString(16).toUpperCase().padStart(4, '0')} opt=[${formatHexByte(d[5])} ${formatHexByte(d[6])} ${formatHexByte(d[7])}]`,
    )
  }
  return parts.join(' · ')
}

export function CapturePanel({ controller, className }: CapturePanelProps) {
  const { t } = useI18n()
  const [entries, setEntries] = useState<PacketLogEntry[]>(() => [...controller.log])
  const [paused, setPaused] = useState(false)
  const [pausedMissed, setPausedMissed] = useState(0)
  const [dirFilter, setDirFilter] = useState<DirectionFilter>('all')
  const [transportFilter, setTransportFilter] = useState<TransportFilter>('all')
  const [query, setQuery] = useState('')
  const [selectedId, setSelectedId] = useState<number | null>(null)
  const [copiedId, setCopiedId] = useState<number | null>(null)

  const pausedRef = useRef(paused)
  pausedRef.current = paused
  const rafRef = useRef(0)
  const missedRef = useRef(0)
  const tableWrapRef = useRef<HTMLDivElement>(null)
  const copyTimerRef = useRef(0)

  useEffect(() => {
    setEntries([...controller.log])
    setPausedMissed(0)
    missedRef.current = 0
    setSelectedId(null)

    const flush = () => {
      rafRef.current = 0
      if (pausedRef.current) {
        setPausedMissed(missedRef.current)
      } else {
        setEntries([...controller.log])
      }
    }

    const unsubscribe = controller.onPacket(() => {
      if (pausedRef.current) {
        missedRef.current += 1
      }
      if (!rafRef.current) {
        rafRef.current = window.requestAnimationFrame(flush)
      }
    })

    return () => {
      unsubscribe()
      if (rafRef.current) {
        window.cancelAnimationFrame(rafRef.current)
        rafRef.current = 0
      }
    }
  }, [controller])

  useEffect(() => () => {
    if (copyTimerRef.current) window.clearTimeout(copyTimerRef.current)
  }, [])

  const togglePause = useCallback(() => {
    const next = !pausedRef.current
    pausedRef.current = next
    setPaused(next)
    if (!next) {
      missedRef.current = 0
      setPausedMissed(0)
      setEntries([...controller.log])
    }
  }, [controller])

  const handleClear = useCallback(() => {
    controller.clearLog()
    missedRef.current = 0
    setPausedMissed(0)
    setEntries([])
    setSelectedId(null)
  }, [controller])

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    const compactQ = q.replace(/[\s:]+/g, '')
    return entries.filter(e => {
      if (dirFilter !== 'all' && e.dir !== dirFilter) return false
      if (transportFilter !== 'all' && e.transport !== transportFilter) return false
      if (!q) return true
      const ridHex = formatHexByte(e.reportId).toLowerCase()
      const fullHex = hexDump(e.data).toLowerCase()
      const compactHex = fullHex.replace(/\s+/g, '')
      return (
        String(e.id) === q ||
        `#${e.id}` === q ||
        `0x${ridHex}`.includes(q) ||
        ridHex === q ||
        fullHex.includes(q) ||
        (compactQ.length >= 2 && compactHex.includes(compactQ))
      )
    })
  }, [entries, dirFilter, transportFilter, query])

  // Auto-scroll log table to the newest packet when unpaused and viewing live stream.
  // Key on the last packet's id rather than filtered.length so scrolling continues after LOG_CAP (500).
  const lastFilteredId = filtered.length > 0 ? filtered[filtered.length - 1].id : null
  useEffect(() => {
    if (paused || lastFilteredId === null) return
    const wrap = tableWrapRef.current
    if (wrap) {
      wrap.scrollTop = wrap.scrollHeight
    }
  }, [lastFilteredId, paused])

  const selectedEntry = useMemo(
    () => (selectedId === null ? null : entries.find(e => e.id === selectedId) ?? null),
    [entries, selectedId],
  )

  const hexRows = useMemo(
    () => (selectedEntry ? buildHexRows(selectedEntry.data) : []),
    [selectedEntry],
  )

  const handleExport = useCallback(() => {
    const payload = {
      exportedAt: new Date().toISOString(),
      isMock: controller.isMock,
      device: controller.info
        ? {
            vendorId: controller.info.vendorId,
            productId: controller.info.productId,
            productName: controller.info.productName,
            usagePage: controller.info.usagePage,
            usage: controller.info.usage,
            outputReportIds: controller.info.outputReportIds,
            featureReportIds: controller.info.featureReportIds,
          }
        : null,
      filters: {
        direction: dirFilter,
        transport: transportFilter,
        query: query.trim() || null,
      },
      totalBuffered: entries.length,
      count: filtered.length,
      packets: filtered.map(e => ({
        id: e.id,
        timestamp: e.timestamp,
        isoTime: new Date(e.timestamp).toISOString(),
        dir: e.dir,
        transport: e.transport,
        reportId: e.reportId,
        reportIdHex: `0x${formatHexByte(e.reportId)}`,
        length: e.data.length,
        hex: hexDump(e.data),
        bytes: Array.from(e.data),
      })),
    }

    const url = URL.createObjectURL(
      new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' }),
    )
    const a = document.createElement('a')
    a.href = url
    a.download = `ak820-capture-${Date.now()}.json`
    a.click()
    URL.revokeObjectURL(url)
  }, [controller.info, controller.isMock, dirFilter, entries.length, filtered, query, transportFilter])

  const handleCopyHex = useCallback(async (entry: PacketLogEntry) => {
    try {
      await navigator.clipboard.writeText(hexDump(entry.data))
      setCopiedId(entry.id)
      if (copyTimerRef.current) window.clearTimeout(copyTimerRef.current)
      copyTimerRef.current = window.setTimeout(() => setCopiedId(null), 1500)
    } catch {
      /* clipboard permission denied */
    }
  }, [])

  const panelClass = className ? `panel stack ${className}` : 'panel stack'

  return (
    <section className={panelClass} aria-labelledby="capture-h">
      <div className="panel__head">
        <div>
          <h2 id="capture-h">
            <Activity aria-hidden /> {t('capture.title')}
          </h2>
          <p className="muted">{t('capture.subtitle')}</p>
        </div>
        <div className="pills">
          <span className={`pill${controller.isMock ? ' pill--demo' : ' pill--ok'}`}>
            {controller.isMock ? t('capture.mockModeNote') : t('capture.liveModeNote')}
          </span>
          <span className="pill mono">
            {t('capture.packetsCount', { shown: filtered.length, total: entries.length })}
          </span>
          {paused && (
            <span className="pill pill--demo">
              {t('capture.pausedBadge', { missed: pausedMissed })}
            </span>
          )}
        </div>
      </div>

      <div className="toolbar-row">
        <div className="seg seg--pill capture__seg" role="radiogroup" aria-label={t('capture.colDir')}>
          {(
            [
              ['all', t('capture.filterAll')],
              ['in', t('capture.filterIn')],
              ['out', t('capture.filterOut')],
            ] as const
          ).map(([val, label]) => (
            <button
              key={val}
              type="button"
              role="radio"
              aria-checked={dirFilter === val}
              onClick={() => setDirFilter(val)}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="seg seg--pill capture__seg" role="radiogroup" aria-label={t('capture.colTransport')}>
          {(
            [
              ['all', t('capture.transportAll')],
              ['output', t('capture.transportOutput')],
              ['feature', t('capture.transportFeature')],
              ['input', t('capture.transportInput')],
            ] as const
          ).map(([val, label]) => (
            <button
              key={val}
              type="button"
              role="radio"
              aria-checked={transportFilter === val}
              onClick={() => setTransportFilter(val)}
            >
              {label}
            </button>
          ))}
        </div>

        <div style={{ position: 'relative', display: 'inline-flex', alignItems: 'center' }}>
          <Search
            aria-hidden
            style={{
              position: 'absolute',
              left: 9,
              width: 14,
              height: 14,
              color: 'var(--ink-3)',
              pointerEvents: 'none',
            }}
          />
          <input
            type="text"
            className="input input--sm mono"
            value={query}
            onChange={e => setQuery(e.target.value)}
            placeholder={t('capture.searchPlaceholder')}
            aria-label={t('capture.searchPlaceholder')}
            style={{ paddingLeft: 28, paddingRight: query ? 26 : 8, width: 170 }}
          />
          {query && (
            <button
              type="button"
              className="btn--ghost"
              onClick={() => setQuery('')}
              aria-label={t('capture.clear')}
              style={{
                position: 'absolute',
                right: 4,
                border: 0,
                padding: 2,
                display: 'grid',
                borderRadius: 4,
                cursor: 'pointer',
              }}
            >
              <X aria-hidden style={{ width: 13, height: 13 }} />
            </button>
          )}
        </div>

        <div className="toolbar-row__end actions">
          <button type="button" className="btn btn--outline btn--sm" onClick={togglePause}>
            {paused ? <Play aria-hidden /> : <Pause aria-hidden />}
            {paused ? t('capture.resume') : t('capture.pause')}
          </button>
          <button
            type="button"
            className="btn btn--outline btn--sm"
            onClick={handleClear}
            disabled={entries.length === 0}
          >
            <Trash2 aria-hidden />
            {t('capture.clear')}
          </button>
          <button
            type="button"
            className="btn btn--outline btn--sm"
            onClick={handleExport}
            disabled={filtered.length === 0}
          >
            <Download aria-hidden />
            {t('capture.exportJson')}
          </button>
        </div>
      </div>

      {filtered.length === 0 ? (
        <p className="empty">
          {entries.length === 0 ? t('capture.empty') : t('capture.emptyFiltered')}
        </p>
      ) : (
        <div ref={tableWrapRef} className="table-wrap">
          <table className="table table--mono">
            <thead>
              <tr>
                <th>{t('capture.colId')}</th>
                <th>{t('capture.colTime')}</th>
                <th>{t('capture.colDir')}</th>
                <th>{t('capture.colTransport')}</th>
                <th>{t('capture.colReportId')}</th>
                <th>{t('capture.colLen')}</th>
                <th>{t('capture.colHex')}</th>
              </tr>
            </thead>
            <tbody>
              {filtered.map(entry => {
                const isSelected = selectedId === entry.id
                const cellStyle = isSelected ? { background: 'var(--mustard-2)' } : undefined
                return (
                  <tr
                    key={entry.id}
                    onClick={() => setSelectedId(prev => (prev === entry.id ? null : entry.id))}
                    aria-selected={isSelected}
                    style={{ cursor: 'pointer' }}
                  >
                    <td style={cellStyle}>{entry.id}</td>
                    <td style={cellStyle}>{formatTimestamp(entry.timestamp)}</td>
                    <td style={cellStyle}>
                      <span className={`dir dir--${entry.dir}`}>
                        {entry.dir === 'in' ? <ArrowDownLeft aria-hidden /> : <ArrowUpRight aria-hidden />}
                        {entry.dir === 'in' ? t('capture.dirIn') : t('capture.dirOut')}
                      </span>
                    </td>
                    <td style={cellStyle}>{entry.transport}</td>
                    <td style={cellStyle}>0x{formatHexByte(entry.reportId)}</td>
                    <td style={cellStyle}>{entry.data.length}</td>
                    <td className="table__hex" style={cellStyle}>{formatPreviewHex(entry.data)}</td>
                  </tr>
                )
              })}
            </tbody>
          </table>
        </div>
      )}

      {selectedEntry ? (
        <div
          className="panel"
          style={{ background: 'var(--surface-2)', boxShadow: 'none', padding: '12px 14px' }}
          aria-label={t('capture.inspectorTitle')}
        >
          <div className="panel__head" style={{ marginBottom: 8 }}>
            <div className="pills">
              <strong className="mono">
                {t('capture.inspectorTitle')} #{selectedEntry.id}
              </strong>
              <span className={`dir dir--${selectedEntry.dir}`}>
                {selectedEntry.dir === 'in' ? <ArrowDownLeft aria-hidden /> : <ArrowUpRight aria-hidden />}
                {selectedEntry.dir === 'in' ? t('capture.dirIn') : t('capture.dirOut')}
              </span>
              <span className="pill mono">{selectedEntry.transport}</span>
              <span className="pill mono">RID 0x{formatHexByte(selectedEntry.reportId)}</span>
              <span className="pill mono">{selectedEntry.data.length} B</span>
              <span className="muted mono" style={{ fontSize: 12 }}>
                {formatTimestamp(selectedEntry.timestamp)}
              </span>
            </div>
            <div className="actions">
              <button
                type="button"
                className="btn btn--outline btn--sm"
                onClick={() => void handleCopyHex(selectedEntry)}
              >
                {copiedId === selectedEntry.id ? <Check aria-hidden /> : <Copy aria-hidden />}
                {copiedId === selectedEntry.id ? t('capture.copied') : t('capture.copyHex')}
              </button>
              <button
                type="button"
                className="icon-btn"
                onClick={() => setSelectedId(null)}
                aria-label={t('toast.dismiss')}
                title={t('toast.dismiss')}
              >
                <X aria-hidden />
              </button>
            </div>
          </div>

          <p className="muted mono" style={{ fontSize: 12, marginBottom: 8 }}>
            {t('capture.headerDecode')}: {describeFrameBytes(selectedEntry)}
          </p>

          <div className="table-wrap table-wrap--short" style={{ background: 'var(--surface)' }}>
            <table className="table table--mono">
              <thead>
                <tr>
                  <th>{t('capture.offset')}</th>
                  <th>00 01 02 03 04 05 06 07 &nbsp; 08 09 0A 0B 0C 0D 0E 0F</th>
                  <th>{t('capture.ascii')}</th>
                </tr>
              </thead>
              <tbody>
                {hexRows.map(row => (
                  <tr key={row.offset}>
                    <td className="muted">{row.offset}</td>
                    <td>
                      <span style={{ display: 'inline-flex', gap: 5, flexWrap: 'nowrap' }}>
                        {row.bytes.map((b, idx) => (
                          <span
                            key={idx}
                            style={{
                              marginLeft: idx === 8 ? 6 : 0,
                              color: b.zero ? 'var(--ink-3)' : 'var(--ink)',
                              fontWeight: b.zero ? 400 : 700,
                              opacity: b.zero ? 0.65 : 1,
                            }}
                          >
                            {b.hex}
                          </span>
                        ))}
                      </span>
                    </td>
                    <td className="table__hex">{row.ascii}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : (
        entries.length > 0 && (
          <p className="muted" style={{ fontSize: 12 }}>
            {t('capture.inspectorHint')}
          </p>
        )
      )}
    </section>
  )
}
