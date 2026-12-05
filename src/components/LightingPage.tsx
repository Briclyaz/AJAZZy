import type { ReactNode } from 'react'
import { Shuffle, ArrowRight, ArrowLeft, ArrowUp, ArrowDown } from 'lucide-react'
import type { HfdLedEffect, LightingState, ProtocolFamilyResolved } from '../lib/types'
import { DEFAULT_MODE_ORDER, MAX_BRIGHTNESS, MAX_SPEED, MODE_STATIC, clampDirection } from '../lib/protocol'
import { HFD_LED_MODES, HFD_LED_HEARTBEAT_MODE } from '../lib/hfdProtocol'
import { translateHfdModeName, useI18n } from '../lib/i18n'
import { hfdModeIcon, modeIcon } from './modeIcons'
import { ColorPicker } from './ColorPicker'

interface Props {
  lighting: LightingState
  modes: string[]
  onChange: (next: LightingState) => void
  footer?: ReactNode
  family?: ProtocolFamilyResolved
  hfdLighting?: HfdLedEffect
  onHfdChange?: (next: HfdLedEffect) => void
  lightPositionControl?: number
  onLightPositionChange?: (pos: number) => void
}

const range = (n: number) => Array.from({ length: n + 1 }, (_, i) => i)
const HFD_LEVELS = [1, 2, 3, 4, 5] as const

export function LightingPage({
  lighting,
  modes,
  onChange,
  footer,
  family = 'evision',
  hfdLighting,
  onHfdChange,
  lightPositionControl,
  onLightPositionChange,
}: Props) {
  const { lang, t, modeName } = useI18n()

  if (family === 'hfd' && hfdLighting && onHfdChange) {
    const patchHfd = (patch: Partial<HfdLedEffect>) => onHfdChange({ ...hfdLighting, ...patch })
    const isOff = hfdLighting.mode === 0
    const isStatic = hfdLighting.mode === 1
    const isHeartbeat = hfdLighting.mode === HFD_LED_HEARTBEAT_MODE
    const rainbow = hfdLighting.colorMode === 1
    // Put Static (1) first, followed by animated effects (2..19), Custom (128), Heartbeat (254), and Off (0).
    const orderedModes = [
      ...HFD_LED_MODES.filter(m => m.id === 1),
      ...HFD_LED_MODES.filter(m => m.id >= 2 && m.id <= 19),
      ...HFD_LED_MODES.filter(m => m.id === 128 || m.id === 254 || m.id === 0),
    ]

    return (
      <div className="lighting">
        <section className="panel lighting__modes" aria-labelledby="modes-h">
          <div className="panel__head">
            <h2 id="modes-h">{t('lighting.effect')}</h2>
            <span className="muted">{t('lighting.effectsCount', { count: orderedModes.length })}</span>
          </div>
          <div className="tiles" role="radiogroup" aria-label={t('lighting.effect')}>
            {orderedModes.map(m => {
              const Icon = hfdModeIcon(m.id)
              const on = hfdLighting.mode === m.id
              return (
                <button
                  key={m.id}
                  type="button"
                  role="radio"
                  aria-checked={on}
                  className={`tile${on ? ' tile--on' : ''}`}
                  onClick={() => patchHfd(m.id === 1 ? { mode: m.id, colorMode: 0 } : { mode: m.id })}
                >
                  <Icon className="tile__icon" aria-hidden />
                  <span className="tile__name">{translateHfdModeName(lang, m.id, m.name)}</span>
                </button>
              )
            })}
          </div>
          {footer}
        </section>

        <section className="panel lighting__controls" aria-label={t('lighting.effect')}>
          <div className="field field--stack">
            <span className="field__label">
              {t('lighting.colour')}
              {rainbow && <em>{t('lighting.randomColoursOn')}</em>}
            </span>
            <ColorPicker
              r={hfdLighting.red}
              g={hfdLighting.green}
              b={hfdLighting.blue}
              onChange={({ r, g, b }) => patchHfd({ red: r, green: g, blue: b, colorMode: 0 })}
            />
          </div>

          {isHeartbeat && (
            <>
              <div className="field field--stack">
                <span className="field__label">{t('lighting.secondaryColour')}</span>
                <ColorPicker
                  r={hfdLighting.secondaryRed}
                  g={hfdLighting.secondaryGreen}
                  b={hfdLighting.secondaryBlue}
                  onChange={({ r, g, b }) =>
                    patchHfd({ secondaryRed: r, secondaryGreen: g, secondaryBlue: b })
                  }
                />
              </div>
              <div className="field">
                <span className="field__label">{t('lighting.subMode')}</span>
                <div className="seg" role="radiogroup" aria-label={t('lighting.subMode')}>
                  {[0, 1, 2, 3].map(v => (
                    <button
                      key={v}
                      type="button"
                      role="radio"
                      aria-checked={hfdLighting.effectModeType === v}
                      onClick={() => patchHfd({ effectModeType: v })}
                    >
                      {v + 1}
                    </button>
                  ))}
                </div>
              </div>
            </>
          )}

          <div className="field">
            <span className="field__label">{t('lighting.brightness')}</span>
            <div className="seg" role="radiogroup" aria-label={t('lighting.brightness')}>
              {HFD_LEVELS.map(v => (
                <button
                  key={v}
                  type="button"
                  role="radio"
                  disabled={isOff}
                  aria-checked={!isOff && hfdLighting.brightness === v}
                  onClick={() => patchHfd({ brightness: v })}
                >
                  {v}
                </button>
              ))}
            </div>
          </div>

          <fieldset className="motion-fields" disabled={isOff || isStatic}>
            <div className="field">
              <span className="field__label" title={t('lighting.speedHint')}>
                {t('lighting.speed')}
              </span>
              <div className="seg" role="radiogroup" aria-label={t('lighting.speed')}>
                {HFD_LEVELS.map(v => (
                  <button
                    key={v}
                    type="button"
                    role="radio"
                    aria-checked={hfdLighting.speed === v}
                    onClick={() => patchHfd({ speed: v })}
                  >
                    {v}
                  </button>
                ))}
              </div>
            </div>

            <div className="field field--split field--split-quad">
              <span className="field__label">{t('lighting.direction')}</span>
              <div className="seg seg--quad" role="radiogroup" aria-label={t('lighting.direction')}>
                {(
                  [
                    [0, ArrowRight, t('lighting.leftToRight')],
                    [1, ArrowLeft, t('lighting.rightToLeft')],
                    [2, ArrowUp, t('lighting.up')],
                    [3, ArrowDown, t('lighting.down')],
                  ] as const
                ).map(([dir, Icon, label]) => (
                  <button
                    key={dir}
                    type="button"
                    role="radio"
                    aria-checked={hfdLighting.direction === dir}
                    onClick={() => patchHfd({ direction: clampDirection(dir) })}
                    title={label}
                    aria-label={label}
                  >
                    <Icon aria-hidden />
                  </button>
                ))}
              </div>
              <label className="toggle" title={t('lighting.randomTitle')}>
                <input
                  type="checkbox"
                  checked={rainbow}
                  onChange={e => patchHfd({ colorMode: e.target.checked ? 1 : 0 })}
                />
                <span className="toggle__track" aria-hidden />
                <Shuffle aria-hidden className="toggle__icon" /> {t('lighting.random')}
              </label>
            </div>
          </fieldset>

          {lightPositionControl !== undefined && onLightPositionChange && lightPositionControl > 0 && (
            <div className="field">
              <span className="field__label">{t('lighting.lightZone')}</span>
              <div className="seg" role="radiogroup" aria-label={t('lighting.lightZone')}>
                {(
                  [
                    [3, t('lighting.zoneAll')],
                    [1, t('lighting.zoneUp')],
                    [2, t('lighting.zoneDown')],
                    [4, t('lighting.zoneOff')],
                  ] as const
                ).map(([pos, label]) => (
                  <button
                    key={pos}
                    type="button"
                    role="radio"
                    aria-checked={lightPositionControl === pos}
                    onClick={() => onLightPositionChange(pos)}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </div>
          )}
        </section>
      </div>
    )
  }

  // EVision / Sonix lighting UI
  const set = (patch: Partial<LightingState>) => onChange({ ...lighting, ...patch })
  const isStatic = lighting.mode === MODE_STATIC
  // Solid colour (mode 06) leads; the rest in firmware order.
  const tiles = [MODE_STATIC, ...DEFAULT_MODE_ORDER.filter(m => m !== MODE_STATIC && modes[m])]

  return (
    <div className="lighting">
      <section className="panel lighting__modes" aria-labelledby="modes-h">
        <div className="panel__head">
          <h2 id="modes-h">{t('lighting.effect')}</h2>
          <span className="muted">{t('lighting.effectsCount', { count: tiles.length })}</span>
        </div>
        <div className="tiles" role="radiogroup" aria-label={t('lighting.effect')}>
          {tiles.map(m => {
            const Icon = modeIcon(m)
            const on = lighting.mode === m
            return (
              <button
                key={m}
                role="radio"
                aria-checked={on}
                className={`tile${on ? ' tile--on' : ''}`}
                onClick={() => set(m === MODE_STATIC ? { mode: m, rainbow: false } : { mode: m })}
              >
                <Icon className="tile__icon" aria-hidden />
                <span className="tile__name">
                  {m === MODE_STATIC ? t('lighting.solidColour') : modeName(m, modes)}
                </span>
              </button>
            )
          })}
        </div>
        {footer}
      </section>

      <section className="panel lighting__controls" aria-label={t('lighting.effect')}>
        <div className="field field--stack">
          <span className="field__label">
            {t('lighting.colour')}
            {lighting.rainbow && <em>{t('lighting.randomColoursOn')}</em>}
          </span>
          <ColorPicker r={lighting.r} g={lighting.g} b={lighting.b} onChange={rgb => set(rgb)} />
        </div>

        <div className="field">
          <span className="field__label">{t('lighting.brightness')}</span>
          <div className="seg" role="radiogroup" aria-label={t('lighting.brightness')}>
            {range(MAX_BRIGHTNESS).map(v => (
              <button
                key={v}
                role="radio"
                aria-checked={lighting.brightness === v}
                onClick={() => set({ brightness: v })}
              >
                {v === 0 ? t('lighting.off') : v}
              </button>
            ))}
          </div>
        </div>

        <fieldset className="motion-fields" disabled={isStatic}>
          <div className="field">
            <span
              className="field__label"
              title={isStatic ? t('lighting.speedStaticHint') : t('lighting.speedHint')}
            >
              {t('lighting.speed')}
            </span>
            <div className="seg" role="radiogroup" aria-label={t('lighting.speed')}>
              {range(MAX_SPEED).map(n => MAX_SPEED - n).map(v => (
                <button
                  key={v}
                  role="radio"
                  aria-checked={lighting.speed === v}
                  onClick={() => set({ speed: v })}
                >
                  {MAX_SPEED - v + 1}
                </button>
              ))}
            </div>
          </div>
          <div className="field field--split">
            <span className="field__label">{t('lighting.direction')}</span>
            <div className="seg" role="radiogroup" aria-label={t('lighting.direction')}>
              <button
                role="radio"
                aria-checked={lighting.direction === 0}
                onClick={() => set({ direction: clampDirection(0) })}
                title={t('lighting.leftToRight')}
                aria-label={t('lighting.leftToRight')}
              >
                <ArrowRight aria-hidden />
              </button>
              <button
                role="radio"
                aria-checked={lighting.direction === 1}
                onClick={() => set({ direction: clampDirection(1) })}
                title={t('lighting.rightToLeft')}
                aria-label={t('lighting.rightToLeft')}
              >
                <ArrowLeft aria-hidden />
              </button>
            </div>
            <label className="toggle" title={t('lighting.randomTitle')}>
              <input
                type="checkbox"
                checked={lighting.rainbow}
                onChange={e => set({ rainbow: e.target.checked })}
              />
              <span className="toggle__track" aria-hidden />
              <Shuffle aria-hidden className="toggle__icon" /> {t('lighting.random')}
            </label>
          </div>
        </fieldset>
      </section>
    </div>
  )
}
