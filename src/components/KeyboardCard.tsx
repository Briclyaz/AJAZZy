// "Your keyboard": what the connected AK820 reports about itself, styled like the
// QC sticker on its back. Supports both EVision/Sonix reads and AK820 MAX ULTRA HE
// (HFD) device info, USB-C vs 2.4G transport, battery %, firmware version, packet size,
// active profile slot, and 2.4G sleep/disconnect warnings.
import { useEffect, useState } from 'react'
import {
  RefreshCw, BadgeCheck, CircleHelp, Cable, Radio, BatteryCharging, Battery, AlertTriangle,
} from 'lucide-react'
import type {
  DeviceInfo,
  HfdDeviceInfo,
  HfdGameMode,
  HfdLedEffect,
  ProtocolFamilyResolved,
} from '../lib/types'
import type { KeyboardReads } from '../lib/report'
import { MAX_SPEED, MODE_STATIC, defaultKeymap, readKeyboardOptions, rgbToHex } from '../lib/protocol'
import {
  HFD_DEFAULT_PACKET_SIZE,
  HFD_LED_CUSTOM_MODE,
  HFD_LED_MODES,
  getConnectType,
  hfdReportRateToHz,
  isHfdDeviceIds,
} from '../lib/hfdProtocol'
import { translateHfdModeName, useI18n } from '../lib/i18n'

export interface KeyboardCardProps {
  info: DeviceInfo | null
  modes: string[]
  readKeyboard: () => Promise<KeyboardReads | null>
  family?: ProtocolFamilyResolved
  hfdDeviceInfo?: HfdDeviceInfo | null
  hfdGameMode?: HfdGameMode | null
  hfdLedEffect?: HfdLedEffect | null
  batteryLevel?: number | null
  chargeStatus?: number
  is24gSleeping?: boolean
  is24gDisconnected?: boolean
  hfdKeymapCount?: number | null
  onRefreshHfd?: () => Promise<unknown>
}

const hex = (n: number, w = 2) => n.toString(16).toUpperCase().padStart(w, '0')
const EVISION_RATE_KEYS = ['options.hz1000', 'options.hz500', 'options.hz250', 'options.hz125'] as const

export function KeyboardCard({
  info,
  modes,
  readKeyboard,
  family,
  hfdDeviceInfo,
  hfdGameMode,
  hfdLedEffect,
  batteryLevel,
  chargeStatus,
  is24gSleeping,
  is24gDisconnected,
  hfdKeymapCount,
  onRefreshHfd,
}: KeyboardCardProps) {
  const { t, lang, modeName } = useI18n()
  const [reads, setReads] = useState<KeyboardReads | null>(null)
  const [busy, setBusy] = useState(false)

  const isHfd = Boolean(
    family === 'hfd' ||
    (family === undefined && info && isHfdDeviceIds(info.vendorId, info.productId)),
  )

  const refresh = () => {
    setBusy(true)
    const op = isHfd && onRefreshHfd
      ? onRefreshHfd()
      : readKeyboard().then(setReads)
    Promise.resolve(op).finally(() => setBusy(false))
  }

  useEffect(() => {
    if (!info) {
      setReads(null)
      return
    }
    if (!isHfd || hfdDeviceInfo === undefined) {
      refresh()
    }
  }, [info]) // eslint-disable-line react-hooks/exhaustive-deps

  if (!info) {
    return (
      <div className="kbcard kbcard--empty">
        <img src="/favicon.svg" alt="" className="kbcard__img" />
        <p>{t('kbcard.emptyHint')}</p>
      </div>
    )
  }

  if (isHfd) {
    const di = hfdDeviceInfo ?? reads?.hfdDeviceInfo ?? null
    const gm = hfdGameMode ?? reads?.hfdGameMode ?? null
    const led = hfdLedEffect ?? reads?.hfdLedEffect ?? null
    const connectType = info.connectType ?? getConnectType(info.vendorId, info.productId)
    const is24g = connectType === '2.4g'
    const bat = is24g ? (batteryLevel ?? reads?.hfdBattery?.level ?? di?.batteryLevel ?? null) : null
    const isCharging = is24g && (
      chargeStatus !== undefined
        ? chargeStatus === 1
        : (reads?.hfdBattery?.charging ?? di?.chargeStatus === 1)
    )
    const pktSize = info.packetSize ?? (connectType === '2.4g' ? HFD_DEFAULT_PACKET_SIZE : 64)
    const verified = isHfdDeviceIds(info.vendorId, info.productId)
    const remapped = hfdKeymapCount ?? reads?.hfdKeymapCount ?? null
    const ledColor = led ? rgbToHex(led.red, led.green, led.blue) : null
    const ledMeta = led ? HFD_LED_MODES.find(m => m.id === led.mode) : undefined
    const ledLabel = led ? translateHfdModeName(lang, led.mode, ledMeta?.name) : null
    const tag = di
      ? `${hex(info.vendorId, 4)}${hex(info.productId, 4)}${(di.version || '0000').replace(/\./g, '')}P${di.currentProfile + 1}`
      : ''
    const bars = [...tag].flatMap(ch => {
      const v = parseInt(ch, 16)
      const safe = Number.isNaN(v) ? 2 : v
      return [safe >> 2, safe & 3]
    })

    return (
      <div className="kbcard">
        <div className="kbcard__head">
          <img src="/favicon.svg" alt="" className="kbcard__img" />
          <div>
            <strong>AK820 MAX ULTRA HE</strong>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px', alignItems: 'center', marginTop: '3px' }}>
              <span className={`kbcard__badge${verified ? '' : ' kbcard__badge--warn'}`} style={{ marginTop: 0 }}>
                {verified
                  ? <><BadgeCheck aria-hidden /> {t('kbcard.verifiedModel')}</>
                  : <><CircleHelp aria-hidden /> {t('kbcard.untestedModel')}</>}
              </span>
              <span className="pill" style={{ padding: '1px 8px', fontSize: '11px', display: 'inline-flex', alignItems: 'center', gap: '4px' }}>
                {connectType === '2.4g' ? <Radio aria-hidden /> : <Cable aria-hidden />}
                {connectType === '2.4g' ? '2.4G' : 'USB-C'}
              </span>
            </div>
          </div>
          <button
            type="button"
            className="icon-btn"
            onClick={refresh}
            disabled={busy}
            aria-label={t('kbcard.readAgain')}
            title={t('kbcard.readAgain')}
          >
            <RefreshCw aria-hidden className={busy ? 'spin' : undefined} />
          </button>
        </div>

        {(is24gDisconnected || is24gSleeping) && (
          <p
            className={is24gDisconnected ? 'notice notice--error' : 'notice'}
            style={
              is24gDisconnected
                ? undefined
                : { background: 'var(--mustard-2)', color: 'var(--mustard-ink)' }
            }
          >
            <AlertTriangle aria-hidden />
            <span>{t(is24gDisconnected ? 'kbcard.disconnect24gWarn' : 'kbcard.sleep24gWarn')}</span>
          </p>
        )}

        <dl className="kbcard__specs">
          <dt>{t('kbcard.usbId')}</dt>
          <dd className="mono">{hex(info.vendorId, 4)}:{hex(info.productId, 4)}</dd>

          <dt>{t('kbcard.connectionMode')}</dt>
          <dd>
            {connectType === '2.4g' ? t('conn.dongle24g') : t('conn.usbWired')}
          </dd>

          <dt>{t('kbcard.packetSize')}</dt>
          <dd className="mono">{pktSize}B</dd>

          <dt>{t('kbcard.batteryLevel')}</dt>
          <dd>
            {!is24g ? (
              <span className="muted">{t('kbcard.batteryUsbNa')}</span>
            ) : bat !== null ? (
              <>
                {isCharging ? <BatteryCharging aria-hidden /> : <Battery aria-hidden />}
                <span className="mono">{t('conn.batteryPercent', { level: bat })}</span>
                <span>
                  · {t(isCharging ? 'conn.charging' : bat >= 100 ? 'conn.batteryFull' : 'conn.discharging')}
                </span>
              </>
            ) : busy ? t('kbcard.reading') : t('kbcard.noReply')}
          </dd>

          <dt>{t('kbcard.firmware')}</dt>
          <dd className="mono">
            {di
              ? `v${di.version || '?'}${di.externalVersion ? ` (${di.externalVersion})` : ''} · ${di.frameVersion === 1 ? 'V2' : 'V1'}`
              : busy ? t('kbcard.reading') : t('kbcard.noReply')}
          </dd>

          <dt>{t('kbcard.activeProfile')}</dt>
          <dd>
            {di
              ? `${t('conn.profileSlot', { slot: di.currentProfile + 1 })}${di.maxProfile && di.maxProfile > 1 ? ` / ${di.maxProfile}` : ''}`
              : '…'}
          </dd>

          {gm && (
            <>
              <dt>{t('kbcard.pollingRate')}</dt>
              <dd className="mono">
                {hfdReportRateToHz(gm.reportRate)} Hz
                {gm.wirelessReportRate > 0 ? ` · 2.4G ${gm.wirelessReportRate} Hz` : ''}
              </dd>
            </>
          )}

          {led && (
            <>
              <dt>{t('kbcard.lightingNow')}</dt>
              <dd>
                <i className="kbcard__swatch" style={{ background: ledColor! }} aria-hidden />
                {ledLabel}
                {led.mode !== 0 && led.mode !== HFD_LED_CUSTOM_MODE && (
                  <> · {t('lighting.brightness').toLowerCase()} {led.brightness} · {t('lighting.speed').toLowerCase()} {led.speed}</>
                )}
              </dd>
            </>
          )}

          {remapped !== null && (
            <>
              <dt>{t('kbcard.remappedKeys')}</dt>
              <dd>{remapped === 0 ? t('kbcard.noneFactory') : remapped}</dd>
            </>
          )}
        </dl>

        {bars.length > 0 && (
          <div className="kbcard__barcode" aria-hidden="true">
            {bars.map((v, i) => <i key={i} style={{ width: 1 + v, opacity: i % 2 ? 0.55 : 0.9 }} />)}
            <span className="mono">{tag}</span>
          </div>
        )}
      </div>
    )
  }

  const verified = info.vendorId === 0x320f && info.productId === 0x505b
  const code = reads?.infoBlock ? [...reads.infoBlock.subarray(4, 9)].map(b => hex(b)).join('') : null
  const l = reads?.lighting
  const colour = l ? rgbToHex(l[6], l[7], l[8]) : null
  const opt = l ? readKeyboardOptions(l) : null
  const factory = defaultKeymap()
  const remapped = reads?.keymap ? reads.keymap.filter((a, i) => a.join() !== factory[i].join()).length : null
  const tag = code ? hex(info.vendorId, 4) + hex(info.productId, 4) + code : ''
  const bars = [...tag].flatMap(ch => { const v = parseInt(ch, 16); return [v >> 2, v & 3] })

  return (
    <div className="kbcard">
      <div className="kbcard__head">
        <img src="/favicon.svg" alt="" className="kbcard__img" />
        <div>
          <strong>{info.productName || 'AK820'}</strong>
          <span className={`kbcard__badge${verified ? '' : ' kbcard__badge--warn'}`}>
            {verified
              ? <><BadgeCheck aria-hidden /> {t('kbcard.verifiedModel')}</>
              : <><CircleHelp aria-hidden /> {t('kbcard.untestedModel')}</>}
          </span>
        </div>
        <button
          type="button"
          className="icon-btn"
          onClick={refresh}
          disabled={busy}
          aria-label={t('kbcard.readAgain')}
          title={t('kbcard.readAgain')}
        >
          <RefreshCw aria-hidden className={busy ? 'spin' : undefined} />
        </button>
      </div>

      <dl className="kbcard__specs">
        <dt>{t('kbcard.usbId')}</dt>
        <dd className="mono">{hex(info.vendorId, 4)}:{hex(info.productId, 4)}</dd>
        <dt>{t('kbcard.boardCode')}</dt>
        <dd className="mono">{code ? code.replace(/(.{4})(.{4})(.*)/, '$1 $2 $3') : busy ? t('kbcard.reading') : t('kbcard.noReply')}</dd>
        <dt>{t('kbcard.lightingNow')}</dt>
        <dd>{l
          ? <><i className="kbcard__swatch" style={{ background: colour! }} aria-hidden />
              {l[1] === MODE_STATIC ? t('topbar.solidColour') : modeName(l[1], modes)} · {l[2] === 0 ? t('lighting.off').toLowerCase() : `${t('lighting.brightness').toLowerCase()} ${l[2]}`}
              {l[1] !== MODE_STATIC && ` · ${t('lighting.speed').toLowerCase()} ${MAX_SPEED - l[3] + 1}`}</>
          : busy ? t('kbcard.reading') : t('kbcard.noReply')}</dd>
        <dt>{t('kbcard.options')}</dt>
        <dd>{opt
          ? `${t('options.winLock')} (${t(opt.winLock ? 'kbcard.on' : 'kbcard.off')}) · ${t('options.wasdSwap')} (${t(opt.wasdSwap ? 'kbcard.on' : 'kbcard.off')}) · ${t(EVISION_RATE_KEYS[opt.pollingRate])}`
          : '…'}</dd>
        <dt>{t('kbcard.remappedKeys')}</dt>
        <dd>{remapped === null ? '…' : remapped === 0 ? t('kbcard.noneFactory') : remapped}</dd>
      </dl>

      {bars.length > 0 && (
        <div className="kbcard__barcode" aria-hidden="true">
          {bars.map((v, i) => <i key={i} style={{ width: 1 + v, opacity: i % 2 ? 0.55 : 0.9 }} />)}
          <span className="mono">{tag}</span>
        </div>
      )}
    </div>
  )
}
