import { useRef, useState } from 'react'
import { BookmarkPlus, Download, Upload, Play, Trash2, Layers, Cpu, Send } from 'lucide-react'
import type {
  HeProfile,
  HfdDeviceInfo,
  LightingState,
  Profile,
  ProtocolFamilyResolved,
} from '../lib/types'
import { rgbToHex } from '../lib/protocol'
import { hfdReportRateToHz, serializeOfficialBackupJson } from '../lib/hfdProtocol'
import { translateHfdModeName, useI18n } from '../lib/i18n'

interface Props {
  profiles: Profile[]
  modes: string[]
  currentLighting: LightingState
  onSave: (profile: Profile) => void
  onDelete: (name: string) => void
  onLoad: (profile: Profile) => void
  onImport: (data: unknown) => void
  family?: ProtocolFamilyResolved
  heProfiles?: HeProfile[]
  currentHeProfile?: HeProfile
  hfdDeviceInfo?: HfdDeviceInfo | null
  onSaveHeProfile?: (name: string) => void
  onDeleteHeProfile?: (name: string) => void
  onLoadHeProfile?: (profile: HeProfile, applyToDevice: boolean) => Promise<void> | void
  onImportHeData?: (data: unknown) => number
  onSwitchOnboardProfile?: (slot0Based: number) => Promise<void> | void
  onNotify?: (message: string, type?: 'success' | 'error' | 'info') => void
}

function downloadJson(filename: string, content: string): void {
  const url = URL.createObjectURL(new Blob([content], { type: 'application/json' }))
  const a = document.createElement('a')
  a.href = url
  a.download = filename
  a.click()
  URL.revokeObjectURL(url)
}

export function ProfilesPanel({
  profiles,
  modes,
  currentLighting,
  onSave,
  onDelete,
  onLoad,
  onImport,
  family = 'evision',
  heProfiles = [],
  currentHeProfile,
  hfdDeviceInfo,
  onSaveHeProfile,
  onDeleteHeProfile,
  onLoadHeProfile,
  onImportHeData,
  onSwitchOnboardProfile,
  onNotify,
}: Props) {
  const { lang, t, modeName } = useI18n()
  const [name, setName] = useState('')
  const [importError, setImportError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const fileInput = useRef<HTMLInputElement | null>(null)

  const localizeImportError = (e: unknown): string => {
    if (e instanceof SyntaxError) return t('profiles.importInvalid')
    const msg = String((e as Error | undefined)?.message ?? '')
    if (/Unsupported backup protocol/i.test(msg)) return t('profiles.importUnsupportedProtocol')
    if (/Invalid AJAZZ backup/i.test(msg)) return t('profiles.importInvalid')
    return msg || t('profiles.importInvalid')
  }

  const isHfd = family === 'hfd' && Boolean(currentHeProfile && onSaveHeProfile)

  if (isHfd && currentHeProfile && onSaveHeProfile) {
    const exists = heProfiles.some(p => p.name === name.trim())
    const maxSlots = hfdDeviceInfo?.maxProfile ?? 0

    const handleSaveHe = () => {
      const trimmed = name.trim()
      if (!trimmed) return
      onSaveHeProfile(trimmed)
      setName('')
    }

    const handleFileHe = (e: React.ChangeEvent<HTMLInputElement>) => {
      const f = e.target.files?.[0]
      if (!f) return
      if (f.size > 4 * 1024 * 1024) {
        setImportError(t('profiles.importTooLargeHe'))
        e.target.value = ''
        return
      }
      const reader = new FileReader()
      reader.onload = () => {
        try {
          const parsed = JSON.parse(String(reader.result)) as unknown
          onImportHeData?.(parsed)
          setImportError(null)
        } catch (err) {
          setImportError(localizeImportError(err))
        }
      }
      reader.readAsText(f)
      e.target.value = ''
    }

    const handleLoadHe = async (p: HeProfile, apply: boolean) => {
      if (!onLoadHeProfile) return
      setBusy(true)
      try {
        await onLoadHeProfile(p, apply)
      } finally {
        setBusy(false)
      }
    }

    const handleSwitchSlot = async (slot: number) => {
      if (!onSwitchOnboardProfile) return
      setBusy(true)
      try {
        await onSwitchOnboardProfile(slot)
      } finally {
        setBusy(false)
      }
    }

    return (
      <div className="stack">
        <div className="panel__head">
          <h2>
            <Layers aria-hidden /> {t('profiles.title')}
          </h2>
        </div>

        {maxSlots > 1 && onSwitchOnboardProfile && (
          <div className="setting setting--stack">
            <div className="setting__text">
              <strong>
                <Cpu aria-hidden style={{ verticalAlign: '-2px', marginRight: 6 }} />
                {t('profiles.onboardSlots')}
              </strong>
              <span className="muted">{t('profiles.onboardHint')}</span>
            </div>
            <div className="seg" role="radiogroup" aria-label={t('profiles.onboardSlots')}>
              {Array.from({ length: maxSlots }, (_, slot) => (
                <button
                  key={slot}
                  type="button"
                  role="radio"
                  disabled={busy}
                  aria-checked={(hfdDeviceInfo?.currentProfile ?? 0) === slot}
                  onClick={() => void handleSwitchSlot(slot)}
                >
                  {t('conn.profileSlot', { slot: slot + 1 })}
                </button>
              ))}
            </div>
          </div>
        )}

        <form
          className="field profiles__form"
          onSubmit={e => {
            e.preventDefault()
            handleSaveHe()
          }}
        >
          <label className="field__label" htmlFor="profile-name">
            {t('profiles.saveAs')}
          </label>
          <div className="field__row">
            <input
              id="profile-name"
              className="input"
              value={name}
              onChange={e => setName(e.target.value)}
              placeholder={t('profiles.placeholder')}
            />
            <button className="btn btn--primary" type="submit" disabled={!name.trim()}>
              <BookmarkPlus aria-hidden /> {exists ? t('profiles.replace') : t('profiles.save')}
            </button>
          </div>
          <span className="muted">{t('profiles.heHint')}</span>
        </form>

        {heProfiles.length === 0 ? (
          <p className="empty">{t('profiles.empty')}</p>
        ) : (
          <ul className="list">
            {heProfiles.map(p => {
              const nonZeroAct = p.magneticAxisRT.find(x => x.triggerKeyStroke > 0)
              const actMm = nonZeroAct ? nonZeroAct.triggerKeyStroke.toFixed(2) : '—'
              const rateHz = hfdReportRateToHz(p.gameMode.reportRate)
              const binds = Object.keys(p.keymap).length + Object.keys(p.fnKeymap).length
              const modeLabel = translateHfdModeName(lang, p.lighting.mode)
              return (
                <li key={p.name} className="list__row">
                  <i
                    className="list__chip"
                    style={{ background: rgbToHex(p.lighting.red, p.lighting.green, p.lighting.blue) }}
                    aria-hidden
                  />
                  <div className="list__main">
                    <strong>{p.name}</strong>
                    <span className="muted">
                      {modeLabel} ·{' '}
                      {t('profiles.heSummary', {
                        actuation: actMm,
                        rate: rateHz,
                        binds,
                        macros: p.macros.length,
                      })}
                    </span>
                  </div>
                  <div className="list__actions">
                    <button
                      type="button"
                      className="btn btn--primary btn--sm"
                      disabled={busy}
                      onClick={() => void handleLoadHe(p, true)}
                    >
                      <Send aria-hidden /> {t('profiles.loadAndApply')}
                    </button>
                    <button
                      type="button"
                      className="btn btn--outline btn--sm"
                      disabled={busy}
                      onClick={() => void handleLoadHe(p, false)}
                    >
                      <Play aria-hidden /> {t('profiles.loadLocal')}
                    </button>
                    <button
                      type="button"
                      className="icon-btn icon-btn--danger"
                      disabled={busy}
                      onClick={() => onDeleteHeProfile?.(p.name)}
                      aria-label={t('profiles.delete', { name: p.name })}
                      title={t('profiles.delete', { name: p.name })}
                    >
                      <Trash2 aria-hidden />
                    </button>
                  </div>
                </li>
              )
            })}
          </ul>
        )}

        <div className="actions">
          <button
            type="button"
            className="btn btn--outline"
            onClick={() => {
              downloadJson(
                `ak820max-${currentHeProfile.name.replace(/[^a-z0-9_-]+/gi, '_') || 'profile'}.json`,
                serializeOfficialBackupJson(currentHeProfile),
              )
              onNotify?.(t('toast.officialExported', { name: currentHeProfile.name }), 'success')
            }}
          >
            <Download aria-hidden /> {t('profiles.exportOfficial')}
          </button>
          <button
            type="button"
            className="btn btn--outline"
            disabled={heProfiles.length === 0}
            onClick={() => {
              downloadJson('ak820max-he-profiles.json', JSON.stringify(heProfiles, null, 2))
              onNotify?.(t('toast.profilesExported'), 'success')
            }}
          >
            <Download aria-hidden /> {t('profiles.exportJson')}
          </button>
          <button type="button" className="btn btn--outline" onClick={() => fileInput.current?.click()}>
            <Upload aria-hidden /> {t('profiles.importAny')}
          </button>
          <input ref={fileInput} type="file" accept=".json,application/json" hidden onChange={handleFileHe} />
        </div>
        {importError && (
          <p className="notice notice--error">
            {t('profiles.importErrorPrefix', { error: importError })}
          </p>
        )}
      </div>
    )
  }

  // EVision / Sonix profiles UI
  const exists = profiles.some(p => p.name === name.trim())

  const handleSave = () => {
    const trimmed = name.trim()
    if (!trimmed) return
    onSave({ name: trimmed, ...currentLighting })
    setName('')
  }

  const handleExport = () => {
    downloadJson('ak820-profiles.json', JSON.stringify(profiles, null, 2))
    onNotify?.(t('toast.profilesExported'), 'success')
  }

  const handleFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const f = e.target.files?.[0]
    if (!f) return
    if (f.size > 512 * 1024) {
      setImportError(t('profiles.importTooLarge'))
      e.target.value = ''
      return
    }
    const reader = new FileReader()
    reader.onload = () => {
      try {
        onImport(JSON.parse(String(reader.result)))
        setImportError(null)
      } catch (err) {
        setImportError(localizeImportError(err))
      }
    }
    reader.readAsText(f)
    e.target.value = ''
  }

  return (
    <div className="stack">
      <div className="panel__head">
        <h2>
          <Layers aria-hidden /> {t('profiles.title')}
        </h2>
      </div>
      <form
        className="field profiles__form"
        onSubmit={e => {
          e.preventDefault()
          handleSave()
        }}
      >
        <label className="field__label" htmlFor="profile-name">
          {t('profiles.saveAs')}
        </label>
        <div className="field__row">
          <input
            id="profile-name"
            className="input"
            value={name}
            onChange={e => setName(e.target.value)}
            placeholder={t('profiles.placeholder')}
          />
          <button className="btn btn--primary" type="submit" disabled={!name.trim()}>
            <BookmarkPlus aria-hidden /> {exists ? t('profiles.replace') : t('profiles.save')}
          </button>
        </div>
        <span className="muted">{t('profiles.hint')}</span>
      </form>

      {profiles.length === 0 ? (
        <p className="empty">{t('profiles.empty')}</p>
      ) : (
        <ul className="list">
          {profiles.map(p => (
            <li key={p.name} className="list__row">
              <i className="list__chip" style={{ background: rgbToHex(p.r, p.g, p.b) }} aria-hidden />
              <div className="list__main">
                <strong>{p.name}</strong>
                <span className="muted">
                  {modeName(p.mode, modes)} · {rgbToHex(p.r, p.g, p.b).toUpperCase()} ·{' '}
                  {t('lighting.brightness').toLowerCase()} {p.brightness} ·{' '}
                  {t('lighting.speed').toLowerCase()} {p.speed}
                  {p.rainbow ? ` · ${t('lighting.unsentRandom')}` : ''}
                </span>
              </div>
              <div className="list__actions">
                <button className="btn btn--outline btn--sm" onClick={() => onLoad(p)}>
                  <Play aria-hidden /> {t('profiles.load')}
                </button>
                <button
                  className="icon-btn icon-btn--danger"
                  onClick={() => onDelete(p.name)}
                  aria-label={t('profiles.delete', { name: p.name })}
                  title={t('profiles.delete', { name: p.name })}
                >
                  <Trash2 aria-hidden />
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      <div className="actions">
        <button className="btn btn--outline" onClick={handleExport} disabled={profiles.length === 0}>
          <Download aria-hidden /> {t('profiles.exportJson')}
        </button>
        <button className="btn btn--outline" onClick={() => fileInput.current?.click()}>
          <Upload aria-hidden /> {t('profiles.importJson')}
        </button>
        <input ref={fileInput} type="file" accept=".json,application/json" hidden onChange={handleFile} />
      </div>
      {importError && (
        <p className="notice notice--error">
          {t('profiles.importErrorPrefix', { error: importError })}
        </p>
      )}
    </div>
  )
}
