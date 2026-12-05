import { useEffect, useState } from 'react'
import {
  Lightbulb, Paintbrush, Keyboard, Layers, Settings, Cable, MousePointerClick,
  Plug, Unplug, CircleCheck, CircleAlert, Info, ChevronDown, X, type LucideIcon,
  Laptop, Send, Copy, Play, Gauge, Activity, Battery, BatteryCharging, Radio, Usb, Moon, WifiOff,
} from 'lucide-react'
import type {
  DeviceInfo, ProtocolFamilyResolved, Settings as AppSettings, StatusMessage, TabId,
} from '../lib/types'
import { useI18n, type TranslationKey } from '../lib/i18n'
import { AUTHOR_HANDLE, CHANGELOG_URL, GITHUB_PROFILE_URL } from '../lib/links'
import { BoardRender } from './BoardRender'

interface NavItem {
  id: TabId
  labelKey: TranslationKey
  icon: LucideIcon
}

const BASE_NAV: readonly NavItem[] = [
  { id: 'lighting', labelKey: 'nav.lighting', icon: Lightbulb },
  { id: 'perkey', labelKey: 'nav.perkey', icon: Paintbrush },
  { id: 'keys', labelKey: 'nav.keys', icon: Keyboard },
  { id: 'he', labelKey: 'nav.magnetic', icon: Gauge },
  { id: 'profiles', labelKey: 'nav.profiles', icon: Layers },
]

const CAPTURE_NAV: NavItem = { id: 'capture', labelKey: 'nav.capture', icon: Activity }
const SETTINGS_NAV: NavItem = { id: 'settings', labelKey: 'nav.settings', icon: Settings }

interface SidebarProps {
  active: TabId | null
  onNavigate: (t: TabId) => void
  info: DeviceInfo | null
  isConnected: boolean
  exploring: boolean
  webHIDSupported: boolean
  family?: ProtocolFamilyResolved
  showCapture?: boolean
  batteryLevel?: number | null
  chargeStatus?: number
  is24gSleeping?: boolean
  is24gDisconnected?: boolean
  onConnect: () => void
  onDisconnect: () => void
}

export function LangSwitcher({ compact }: { compact?: boolean }) {
  const { lang, setLang, t } = useI18n()
  return (
    <div
      className={`seg seg--pill lang-switch${compact ? ' lang-switch--compact' : ''}`}
      role="radiogroup"
      aria-label={t('settings.language')}
    >
      <button type="button" role="radio" aria-checked={lang === 'en'} onClick={() => setLang('en')}>
        EN
      </button>
      <button type="button" role="radio" aria-checked={lang === 'ru'} onClick={() => setLang('ru')}>
        RU
      </button>
    </div>
  )
}

export function Sidebar({
  active,
  onNavigate,
  info,
  isConnected,
  exploring,
  webHIDSupported,
  family = 'evision',
  showCapture = false,
  batteryLevel = null,
  chargeStatus = 0,
  is24gSleeping = false,
  is24gDisconnected = false,
  onConnect,
  onDisconnect,
}: SidebarProps) {
  const { t } = useI18n()

  const navItems = BASE_NAV.filter(n => n.id !== 'he' || family === 'hfd')
  const toolItems = showCapture ? [CAPTURE_NAV, SETTINGS_NAV] : [SETTINGS_NAV]

  const item = (n: NavItem) => {
    const Icon = n.icon
    return (
      <button
        key={n.id}
        className={`nav__item${active === n.id ? ' nav__item--on' : ''}`}
        aria-current={active === n.id ? 'page' : undefined}
        onClick={() => onNavigate(n.id)}
        disabled={!isConnected && !exploring}
      >
        <Icon aria-hidden /> {t(n.labelKey)}
      </button>
    )
  }

  const defaultDeviceLabel = family === 'hfd' ? t('app.deviceMaxHe') : t('app.deviceDefault')
  const is24g = info?.connectType === '2.4g'
  const showHfdMeta = family === 'hfd' && (isConnected || exploring)

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand__row">
          <strong>{t('app.title')}</strong>
          <LangSwitcher compact />
        </div>
        <span>{t('app.subtitle')}</span>
      </div>
      <div className={`device${isConnected ? ' device--on' : ''}`}>
        <img src="/favicon.svg" alt="" className="device__img" />
        <div className="device__text">
          <strong>{info?.productName || defaultDeviceLabel}</strong>
          <span>
            <i className="dot" aria-hidden />
            {isConnected ? t('conn.connected') : exploring ? t('conn.demoMode') : t('conn.notConnected')}
          </span>
        </div>
        {isConnected ? (
          <button
            className="icon-btn"
            onClick={onDisconnect}
            aria-label={t('conn.disconnect')}
            title={t('conn.disconnect')}
          >
            <Unplug aria-hidden />
          </button>
        ) : (
          <button
            className="icon-btn"
            onClick={onConnect}
            disabled={!webHIDSupported}
            aria-label={t('conn.connect')}
            title={t('conn.connect')}
          >
            <Plug aria-hidden />
          </button>
        )}
        {showHfdMeta && (
          <div className="device__meta">
            <span className="pill pill--xs">
              {is24g ? <Radio aria-hidden /> : <Usb aria-hidden />}
              {is24g ? t('conn.dongle24g') : t('conn.usbWired')}
            </span>
            {is24g && batteryLevel !== null && batteryLevel !== undefined && (
              <span className={`pill pill--xs${chargeStatus === 1 ? ' pill--ok' : ''}`}>
                {chargeStatus === 1 ? <BatteryCharging aria-hidden /> : <Battery aria-hidden />}
                {t('conn.batteryPercent', { level: batteryLevel })}
              </span>
            )}
            {is24gSleeping && (
              <span className="pill pill--xs pill--demo">
                <Moon aria-hidden /> {t('conn.sleeping24g')}
              </span>
            )}
            {is24gDisconnected && (
              <span className="pill pill--xs pill--warn">
                <WifiOff aria-hidden /> {t('conn.disconnected24g')}
              </span>
            )}
          </div>
        )}
      </div>
      <nav className="nav" aria-label={t('nav.sections')}>
        {navItems.map(item)}
        <span className="nav__sep" aria-hidden />
        {toolItems.map(item)}
      </nav>
      <div className="sidebar__foot">
        <div className="sidebar__credit">
          <span>{t('app.developedBy')}</span>
          <a
            href={GITHUB_PROFILE_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="sidebar__link sidebar__link--github"
            title={`GitHub @${AUTHOR_HANDLE}`}
            aria-label={`GitHub @${AUTHOR_HANDLE}`}
          >
            <svg className="sidebar__icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path
                fillRule="evenodd"
                clipRule="evenodd"
                d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z"
              />
            </svg>
            <span>{AUTHOR_HANDLE}</span>
          </a>
        </div>
        <p className="sidebar__disclaimer">
          {t('app.version', { version: __APP_VERSION__ })} ·{' '}
          <a
            className="sidebar__whatsnew"
            href={CHANGELOG_URL}
            target="_blank"
            rel="noopener noreferrer"
          >
            {t('app.whatsNew')}
          </a>
        </p>
        <p className="sidebar__disclaimer">{t('app.notAffiliated')}</p>
      </div>
    </aside>
  )
}

interface ConnectProps {
  webHIDSupported: boolean
  settings: AppSettings
  onConnect: () => void
  onExplore: () => void
  onDemoModelChange?: (model: 'ak820' | 'ak820max-he') => void
}

// Shown where USB can't work: phones (no WebHID) and Firefox/Safari. Instead of a
// dead Connect button it says what the app does and hands the link to a computer.
function OpenOnComputer({ onExplore }: { onExplore: () => void }) {
  const { t } = useI18n()
  const [note, setNote] = useState('')
  const url = location.origin + '/'
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(url)
      setNote(t('connect.linkCopied'))
    } catch {
      setNote(url)
    }
  }
  const share = async () => {
    if (!navigator.share) return copy()
    try {
      await navigator.share({ title: t('app.title'), url })
    } catch {
      /* closed the sheet */
    }
  }
  return (
    <div className="pitch">
      <div className="connect__top-tools">
        <LangSwitcher compact />
      </div>
      <BoardRender ariaLabel={t('app.deviceMaxHe')} layout="ak820max-he" glow="#e3b419" motion="wave" speed={1} level={4} wake />
      <h1>{t('connect.pitchTitle')}</h1>
      <p className="pitch__lede">{t('connect.pitchLede')}</p>
      <section className="pitch__desk" aria-label={t('connect.pitchTitle')}>
        <p>
          <Laptop aria-hidden />
          <span>{t('connect.pitchBrowserNote')}</span>
        </p>
        <div className="pitch__actions">
          <button className="btn btn--primary" onClick={share}>
            <Send aria-hidden /> {t('connect.sendLink')}
          </button>
          <button className="btn btn--outline" onClick={copy}>
            <Copy aria-hidden /> {t('connect.copyLink')}
          </button>
        </div>
        <p className="pitch__note" aria-live="polite">
          {note}
        </p>
      </section>
      <button className="btn pitch__demo" onClick={onExplore}>
        <Play aria-hidden /> {t('connect.tryDemo')}
      </button>
      <ul className="pitch__features">
        <li>
          <Lightbulb aria-hidden />
          <div>
            <b>{t('connect.featLighting')}</b>
            <span>{t('connect.featLightingDesc')}</span>
          </div>
        </li>
        <li>
          <Paintbrush aria-hidden />
          <div>
            <b>{t('connect.featPerKey')}</b>
            <span>{t('connect.featPerKeyDesc')}</span>
          </div>
        </li>
        <li>
          <Keyboard aria-hidden />
          <div>
            <b>{t('connect.featKeys')}</b>
            <span>{t('connect.featKeysDesc')}</span>
          </div>
        </li>
        <li>
          <Gauge aria-hidden />
          <div>
            <b>{t('connect.featMagnetic')}</b>
            <span>{t('connect.featMagneticDesc')}</span>
          </div>
        </li>
        <li>
          <Layers aria-hidden />
          <div>
            <b>{t('connect.featProfiles')}</b>
            <span>{t('connect.featProfilesDesc')}</span>
          </div>
        </li>
      </ul>
    </div>
  )
}

export function ConnectScreen({
  webHIDSupported,
  settings,
  onConnect,
  onExplore,
  onDemoModelChange,
}: ConnectProps) {
  const { t } = useI18n()
  if (!webHIDSupported) return <OpenOnComputer onExplore={onExplore} />
  const demoModel = settings.demoModel ?? 'ak820max-he'

  return (
    <div className="connect">
      <BoardRender
        ariaLabel={`${t('app.deviceMaxHe')}, ${t('conn.notConnected')}`}
        layout={demoModel === 'ak820max-he' ? 'ak820max-he' : 'ak820'}
        dim
      />
      <h1>{t('connect.title')}</h1>
      <ol className="connect__steps">
        <li>
          <Cable aria-hidden /> {t('connect.step1')}
        </li>
        <li>
          <MousePointerClick aria-hidden /> {t('connect.step2')}
        </li>
      </ol>
      <div className="connect__actions">
        <button className="btn btn--primary btn--lg" onClick={onConnect}>
          <Plug aria-hidden /> {t('connect.connectBtn')}
        </button>
        <button className="btn btn--outline btn--lg" onClick={onExplore}>
          {t('connect.exploreBtn')}
        </button>
      </div>
      {onDemoModelChange && (
        <div className="connect__demo-model">
          <span className="muted">{t('settings.demoModel')}:</span>
          <div className="seg seg--pill" role="radiogroup" aria-label={t('settings.demoModel')}>
            <button
              type="button"
              role="radio"
              aria-checked={demoModel === 'ak820max-he'}
              onClick={() => onDemoModelChange('ak820max-he')}
            >
              {t('settings.demoAk820MaxHe')}
            </button>
            <button
              type="button"
              role="radio"
              aria-checked={demoModel === 'ak820'}
              onClick={() => onDemoModelChange('ak820')}
            >
              {t('settings.demoAk820')}
            </button>
          </div>
        </div>
      )}
      <details className="trouble">
        <summary>
          {t('connect.troubleTitle')} <ChevronDown aria-hidden />
        </summary>
        <ul>
          <li>{t('connect.troubleCableOrDongle')}</li>
          <li>
            {settings.showAllDevices
              ? t('connect.troubleAllDevicesOn')
              : t('connect.troubleAllDevicesOff')}
          </li>
          <li>{t('connect.troubleLinuxUdev')}</li>
          <li>{t('connect.troubleFactoryReset')}</li>
        </ul>
      </details>
    </div>
  )
}

const TOAST_ICON = { success: CircleCheck, error: CircleAlert, info: Info, '': Info } as const

export function Toast({ status }: { status: StatusMessage }) {
  const { t } = useI18n()
  const [shown, setShown] = useState(true)
  useEffect(() => {
    setShown(true)
    if (status.type === 'error') return
    const timer = window.setTimeout(() => setShown(false), 5000)
    return () => window.clearTimeout(timer)
  }, [status])
  if (!status.message || !shown) return null
  const Icon = TOAST_ICON[status.type]
  const [title, ...rest] = status.message.split('\n')
  return (
    <div key={status.message} className={`toast toast--${status.type || 'info'}`} role="status" aria-live="polite">
      <Icon aria-hidden />
      <span className="toast__title">{title}</span>
      <button className="toast__close" onClick={() => setShown(false)} aria-label={t('toast.dismiss')}>
        <X aria-hidden />
      </button>
      {rest.length > 0 && <span className="toast__detail">{rest.join('\n')}</span>}
      {status.type !== 'error' && <i className="toast__timer" aria-hidden />}
    </div>
  )
}
