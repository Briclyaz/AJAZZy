import { useEffect, useState } from 'react'
import { SlidersHorizontal, RotateCcw } from 'lucide-react'
import { POLLING_RATES, type KeyboardOptions } from '../lib/protocol'
import {
  HFD_RESET_SUBCMD,
  HFD_STANDARD_REPORT_RATES,
  decodeLockMask,
  encodeLockMask,
  hfdReportRateToHz,
  hzToHfdReportRate,
} from '../lib/hfdProtocol'
import type { HfdGameMode, ProtocolFamilyResolved } from '../lib/types'
import { useI18n } from '../lib/i18n'

interface Props {
  isLive: boolean
  onRead: () => Promise<KeyboardOptions | null>
  onWrite: (opt: KeyboardOptions) => void
  family?: ProtocolFamilyResolved
  connectType?: 'usb' | '2.4g'
  hfdGameMode?: HfdGameMode
  onWriteHfdGameMode?: (gm: HfdGameMode) => Promise<void> | void
  onFactoryReset?: (subcmd: number) => Promise<void> | void
}

const DEFAULTS: KeyboardOptions = { wasdSwap: false, winLock: false, pollingRate: 0 }
const SLEEP_OPTIONS = [0, 1, 3, 5, 10, 15, 20, 30] as const

// The vendor app's "Other Settings": stored in the keyboard's lighting block
// (bytes 19 / 21 / 22) for EVision, or 56-byte GAME_MODE (0x11/0x21) for HFD.
export function KeyboardOptionsPanel({
  isLive,
  onRead,
  onWrite,
  family = 'evision',
  connectType = 'usb',
  hfdGameMode,
  onWriteHfdGameMode,
  onFactoryReset,
}: Props) {
  const { t } = useI18n()
  const [opt, setOpt] = useState<KeyboardOptions>(DEFAULTS)
  const [loaded, setLoaded] = useState(false)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    if (family === 'hfd') return
    if (!isLive) {
      setLoaded(false)
      return
    }
    let alive = true
    onRead().then(o => {
      if (alive && o) {
        setOpt(o)
        setLoaded(true)
      }
    })
    return () => {
      alive = false
    }
  }, [family, isLive, onRead])

  if (family === 'hfd' && hfdGameMode && onWriteHfdGameMode) {
    const locks = decodeLockMask(hfdGameMode.gameMode)
    const currentHz = hfdReportRateToHz(hfdGameMode.reportRate)

    const updateGm = async (patch: Partial<HfdGameMode>) => {
      const next = { ...hfdGameMode, ...patch }
      setBusy(true)
      try {
        await onWriteHfdGameMode(next)
      } finally {
        setBusy(false)
      }
    }

    const updateLocks = (patch: Partial<typeof locks>) => {
      void updateGm({ gameMode: encodeLockMask({ ...locks, ...patch }) })
    }

    const triggerReset = async (subcmd: number) => {
      if (!onFactoryReset) return
      setBusy(true)
      try {
        await onFactoryReset(subcmd)
      } finally {
        setBusy(false)
      }
    }

    return (
      <section className="panel" aria-labelledby="opts-h">
        <div className="panel__head">
          <h2 id="opts-h">
            <SlidersHorizontal aria-hidden /> {t('options.title')}
          </h2>
        </div>

        <p className="muted" style={{ fontSize: '11.5px', margin: 0 }}>
          {isLive ? t('options.readFromDevice') : t('topbar.demoNothingSent')}
        </p>

        <div className="field">
          <span className="field__label">{t('options.wiredPollingRate')}</span>
          <div className="seg" role="radiogroup" aria-label={t('options.wiredPollingRate')}>
            {HFD_STANDARD_REPORT_RATES.map(hz => (
              <button
                key={hz}
                type="button"
                role="radio"
                disabled={busy}
                aria-checked={currentHz === hz}
                onClick={() => void updateGm({ reportRate: hzToHfdReportRate(hz) })}
              >
                {hz} Hz
              </button>
            ))}
          </div>
          {connectType === '2.4g' && (
            <span className="muted" style={{ fontSize: '11px' }}>
              {t('options.polling24gNote')}
            </span>
          )}
        </div>

        <div className="options__toggles">
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={locks.isDisableWinKey}
              onChange={e => updateLocks({ isDisableWinKey: e.target.checked })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.disableWin')}
          </label>
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={locks.isDisableAltTab}
              onChange={e => updateLocks({ isDisableAltTab: e.target.checked })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.disableAltTab')}
          </label>
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={locks.isDisableAltF4}
              onChange={e => updateLocks({ isDisableAltF4: e.target.checked })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.disableAltF4')}
          </label>
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={hfdGameMode.fnSwitch === 1}
              onChange={e => void updateGm({ fnSwitch: e.target.checked ? 1 : 0 })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.fnSwitch')}
          </label>
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={hfdGameMode.nkroSwitch === 1}
              onChange={e => void updateGm({ nkroSwitch: e.target.checked ? 1 : 0 })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.nkroSwitch')}
          </label>
          <label className="toggle">
            <input
              type="checkbox"
              disabled={busy}
              checked={hfdGameMode.singleKeyWakeup === 1}
              onChange={e => void updateGm({ singleKeyWakeup: e.target.checked ? 1 : 0 })}
            />
            <span className="toggle__track" aria-hidden /> {t('options.singleKeyWakeup')}
          </label>
        </div>

        <div className="options__grid">
          <label className="field">
            <span className="field__label">{t('options.osMode')}</span>
            <select
              className="input input--sm"
              disabled={busy}
              value={hfdGameMode.systemMode}
              onChange={e => void updateGm({ systemMode: Number(e.target.value) })}
            >
              <option value={0}>{t('options.osWin')}</option>
              <option value={1}>{t('options.osMac')}</option>
              <option value={2}>{t('options.osIos')}</option>
              <option value={3}>{t('options.osAndroid')}</option>
            </select>
          </label>

          <label className="field">
            <span className="field__label">{t('options.sleepTimeout')}</span>
            <select
              className="input input--sm"
              disabled={busy}
              value={hfdGameMode.sleepTime}
              onChange={e => void updateGm({ sleepTime: Number(e.target.value) })}
            >
              {!SLEEP_OPTIONS.includes(hfdGameMode.sleepTime as (typeof SLEEP_OPTIONS)[number]) && (
                <option value={hfdGameMode.sleepTime}>
                  {t('conn.sleepMinutes', { minutes: hfdGameMode.sleepTime })}
                </option>
              )}
              {SLEEP_OPTIONS.map(m => (
                <option key={m} value={m}>
                  {m === 0 ? t('conn.sleepOff') : t('conn.sleepMinutes', { minutes: m })}
                </option>
              ))}
            </select>
          </label>

          <label className="field">
            <span className="field__label">{t('options.officePreset')}</span>
            <select
              className="input input--sm"
              disabled={busy}
              value={hfdGameMode.officeMode ?? 0}
              onChange={e => void updateGm({ officeMode: Number(e.target.value) })}
            >
              <option value={0}>{t('options.presetCustom')}</option>
              <option value={1}>{t('options.presetWork')}</option>
              <option value={2}>{t('options.presetNovice')}</option>
              <option value={3}>{t('options.presetGame')}</option>
            </select>
          </label>

          <label className="field">
            <span className="field__label">{t('options.keyDelay')}</span>
            <select
              className="input input--sm"
              disabled={busy}
              value={hfdGameMode.keyDelay}
              onChange={e => void updateGm({ keyDelay: Number(e.target.value) })}
            >
              {[0, 1, 2, 3, 4, 5].map(v => (
                <option key={v} value={v}>
                  {v === 0 ? t('options.presetCustom') : `${v}`}
                </option>
              ))}
            </select>
          </label>

          <label className="field">
            <span className="field__label">{t('options.pushButtonMode')}</span>
            <select
              className="input input--sm"
              disabled={busy}
              value={hfdGameMode.pushButtonMode}
              onChange={e => void updateGm({ pushButtonMode: Number(e.target.value) })}
            >
              {[0, 1, 2].map(v => (
                <option key={v} value={v}>
                  #{v + 1}
                </option>
              ))}
            </select>
          </label>
        </div>

        {onFactoryReset && (
          <div className="field">
            <span className="field__label">{t('options.factoryReset')}</span>
            <div className="actions">
              <button
                type="button"
                className="btn btn--outline btn--sm"
                disabled={busy}
                onClick={() => void triggerReset(HFD_RESET_SUBCMD.KEYS)}
              >
                <RotateCcw aria-hidden /> {t('options.resetKeys')}
              </button>
              <button
                type="button"
                className="btn btn--outline btn--sm"
                disabled={busy}
                onClick={() => void triggerReset(HFD_RESET_SUBCMD.LIGHTING)}
              >
                {t('options.resetLighting')}
              </button>
              <button
                type="button"
                className="btn btn--outline btn--sm"
                disabled={busy}
                onClick={() => void triggerReset(HFD_RESET_SUBCMD.MACRO)}
              >
                {t('options.resetMacros')}
              </button>
              <button
                type="button"
                className="btn btn--danger btn--sm"
                disabled={busy}
                onClick={() => void triggerReset(HFD_RESET_SUBCMD.ALL)}
              >
                {t('options.resetAll')}
              </button>
            </div>
          </div>
        )}
      </section>
    )
  }

  const change = (next: KeyboardOptions) => {
    setOpt(next)
    onWrite(next)
  }

  return (
    <section className="panel" aria-labelledby="opts-h">
      <div className="panel__head">
        <h2 id="opts-h">
          <SlidersHorizontal aria-hidden /> {t('options.title')}
        </h2>
      </div>
      <p className="muted" style={{ fontSize: '11.5px', margin: 0 }}>
        {isLive
          ? loaded
            ? t('options.readFromDevice')
            : t('options.reading')
          : t('options.connectToChange')}
      </p>
      <div className="options__toggles">
        <label className="toggle">
          <input
            type="checkbox"
            disabled={!loaded}
            checked={opt.winLock}
            onChange={e => change({ ...opt, winLock: e.target.checked })}
          />
          <span className="toggle__track" aria-hidden /> {t('options.winLock')}
        </label>
        <label className="toggle">
          <input
            type="checkbox"
            disabled={!loaded}
            checked={opt.wasdSwap}
            onChange={e => change({ ...opt, wasdSwap: e.target.checked })}
          />
          <span className="toggle__track" aria-hidden /> {t('options.wasdSwap')}
        </label>
      </div>
      <div className="field">
        <span className="field__label">{t('options.pollingRate')}</span>
        <div className="seg" role="radiogroup" aria-label={t('options.pollingRate')}>
          {POLLING_RATES.map((r, i) => (
            <button
              key={r}
              role="radio"
              aria-checked={opt.pollingRate === i}
              disabled={!loaded}
              onClick={() => change({ ...opt, pollingRate: i as KeyboardOptions['pollingRate'] })}
            >
              {r}
            </button>
          ))}
        </div>
      </div>
    </section>
  )
}
