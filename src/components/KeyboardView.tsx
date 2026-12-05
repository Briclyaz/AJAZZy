import { useCallback, useEffect, useRef, useState } from 'react'
import { PaintBucket, Eraser, Pipette, Send } from 'lucide-react'
import { KEY_LAYOUT, type KeyDef } from '../lib/keymap'
import { AK820MAX_KEY_LAYOUT } from '../lib/ak820maxLayout'
import { LED_COUNT, buildCustomColorPackets, hexToRgb, rgbToHex, DEFAULT_PALETTE } from '../lib/protocol'
import {
  HFD_DEFAULT_PACKET_SIZE,
  HFD_LED_CUSTOM_MODE,
  HFD_MATRIX_SLOTS,
  buildHfdSetCustomLedPackets,
  buildHfdSetLedEffectPackets,
  defaultHfdLedEffect,
} from '../lib/hfdProtocol'
import { useI18n } from '../lib/i18n'
import type { HfdCustomLed, HfdLedEffect, LightingState, ProtocolFamilyResolved } from '../lib/types'
import { BoardRender } from './BoardRender'

export interface KeyboardViewProps {
  lighting: LightingState
  isLive: boolean
  family: ProtocolFamilyResolved
  onApplyPerKey: (packets: Uint8Array[]) => void
  hfdCustomLeds?: readonly HfdCustomLed[]
  hfdLighting?: HfdLedEffect
  packetSize?: number
  onApplyHfdPerKey?: (leds: HfdCustomLed[]) => Promise<void> | void
}

function colorsFromHfdLeds(
  leds: readonly HfdCustomLed[],
  fallbackHex: string,
  preserveAllOff = false,
): string[] {
  const hasLit = leds.some(l => l.red > 0 || l.green > 0 || l.blue > 0)
  if (!hasLit && !preserveAllOff) return Array.from({ length: HFD_MATRIX_SLOTS }, () => fallbackHex)
  return Array.from({ length: HFD_MATRIX_SLOTS }, (_, i) => {
    const entry = leds[i]
    return entry ? rgbToHex(entry.red, entry.green, entry.blue) : '#000000'
  })
}

// Per-key RGB: paint keys on the board, then send all 128 LEDs (EVision CMD 0x0B
// or HFD 0x24 + 0x23 mode 128) and switch to Custom mode.
export function KeyboardView({
  lighting,
  isLive,
  family,
  onApplyPerKey,
  hfdCustomLeds,
  hfdLighting,
  packetSize,
  onApplyHfdPerKey,
}: KeyboardViewProps) {
  const { t } = useI18n()
  const isHfd = family === 'hfd'
  const layout = isHfd ? 'ak820max-he' : 'ak820'
  const activeKeys: readonly KeyDef[] = isHfd ? AK820MAX_KEY_LAYOUT : KEY_LAYOUT
  const totalLeds = isHfd ? HFD_MATRIX_SLOTS : LED_COUNT
  const isCustomHfdMode = hfdLighting?.mode === HFD_LED_CUSTOM_MODE

  const [keyColors, setKeyColors] = useState<string[]>(() => {
    const baseHex = rgbToHex(lighting.r, lighting.g, lighting.b)
    if (isHfd && hfdCustomLeds?.length) {
      return colorsFromHfdLeds(hfdCustomLeds, baseHex, isCustomHfdMode)
    }
    return Array.from({ length: totalLeds }, () => baseHex)
  })
  const [selected, setSelected] = useState<number | null>(null)
  const [paint, setPaint] = useState(() => rgbToHex(lighting.r, lighting.g, lighting.b))
  const prevHfdLedsRef = useRef(hfdCustomLeds)

  useEffect(() => {
    setSelected(null)
  }, [family])

  useEffect(() => {
    if (!isHfd || !hfdCustomLeds || prevHfdLedsRef.current === hfdCustomLeds) return
    prevHfdLedsRef.current = hfdCustomLeds
    const hasLit = hfdCustomLeds.some(l => l.red > 0 || l.green > 0 || l.blue > 0)
    if (hasLit || isCustomHfdMode) {
      setKeyColors(colorsFromHfdLeds(hfdCustomLeds, '#000000', true))
    }
  }, [isHfd, hfdCustomLeds, isCustomHfdMode])

  const paintKey = useCallback((k: KeyDef) => {
    setSelected(k.id)
    setKeyColors(prev => prev.map((c, i) => (i === k.id ? paint : c)))
  }, [paint])

  const fill = (hex: string) => setKeyColors(Array.from({ length: totalLeds }, () => hex))

  const apply = () => {
    if (isHfd) {
      const leds: HfdCustomLed[] = keyColors.slice(0, HFD_MATRIX_SLOTS).map((hex, ledId) => {
        const { r, g, b } = hexToRgb(hex)
        return { ledId, red: r, green: g, blue: b }
      })
      if (onApplyHfdPerKey) {
        void onApplyHfdPerKey(leds)
        return
      }
      const pktSize = packetSize ?? HFD_DEFAULT_PACKET_SIZE
      const baseEffect: HfdLedEffect = {
        ...(hfdLighting ?? defaultHfdLedEffect()),
        mode: HFD_LED_CUSTOM_MODE,
        brightness: Math.max(0, Math.min(5, lighting.brightness)),
      }
      onApplyPerKey([
        ...buildHfdSetCustomLedPackets(leds, pktSize),
        ...buildHfdSetLedEffectPackets(baseEffect, pktSize),
      ])
      return
    }
    const buf = new Uint8Array(LED_COUNT * 3)
    keyColors.forEach((hex, i) => { const { r, g, b } = hexToRgb(hex); buf.set([r, g, b], i * 3) })
    onApplyPerKey(buildCustomColorPackets(buf))
  }

  const sel = activeKeys.find(k => k.id === selected)
  const brightness = isHfd && hfdLighting ? hfdLighting.brightness : lighting.brightness

  return (
    <div className="page page--fit">
      <div className="stage">
        <BoardRender
          ariaLabel={t('perkey.boardAria')}
          layout={layout}
          overlay={k => ({ led: keyColors[k.id] })}
          selected={selected}
          onKeyClick={paintKey}
          dim={brightness === 0}
        />
      </div>
      <section className="panel toolbar" aria-label={t('perkey.paintColour')}>
        <div className="field field--inline">
          <span className="field__label">{t('perkey.paintColour')}</span>
          <div className="swatches">
            {DEFAULT_PALETTE.map(c => (
              <button
                key={c}
                type="button"
                className={`swatch${c === paint ? ' swatch--on' : ''}`}
                style={{ background: c }}
                onClick={() => setPaint(c)}
                aria-label={`${t('perkey.paintColour')} ${c.toUpperCase()}`}
              />
            ))}
            <label className="swatch swatch--custom" title={t('perkey.anyColour')}>
              <Pipette aria-hidden />
              <input
                type="color"
                value={paint}
                onChange={e => setPaint(e.target.value)}
                aria-label={t('perkey.anyColour')}
              />
            </label>
          </div>
        </div>
        <div className="toolbar__actions">
          <button type="button" className="btn btn--outline" onClick={() => fill(paint)}>
            <PaintBucket aria-hidden /> {t('perkey.fillAll')}
          </button>
          <button type="button" className="btn btn--outline" onClick={() => fill('#000000')}>
            <Eraser aria-hidden /> {t('perkey.clearAll')}
          </button>
          <button type="button" className="btn btn--primary" onClick={apply}>
            <Send aria-hidden /> {t(isLive ? 'perkey.applyLive' : 'perkey.applyDemo')}
          </button>
        </div>
        <p className="muted toolbar__note">
          {sel ? (
            <>{t('perkey.paintedKey', { key: sel.label, color: keyColors[sel.id].toUpperCase() })} </>
          ) : (
            <>{t('perkey.clickToPaint')} </>
          )}
          {t('perkey.noteSuffix', { count: totalLeds })}
          {family === 'sonix' && <> {t('perkey.sonixUnverified')}</>}
        </p>
      </section>
    </div>
  )
}
