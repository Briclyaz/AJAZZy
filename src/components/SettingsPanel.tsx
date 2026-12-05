import { useState } from 'react'
import { Settings as SettingsIcon, Trash2, Bug, Download } from 'lucide-react'
import type { ProtocolFamily, ReportIdMode, Settings } from '../lib/types'
import { useI18n } from '../lib/i18n'
import { CHANGELOG_URL, ISSUE_URL } from '../lib/links'

type Report = { title: string; summary: string; full: string }

interface Props {
  settings: Settings
  onChange: (next: Settings) => void
  onReset: () => void
  onReport: () => Promise<Report>
}

export function SettingsPanel({ settings, onChange, onReset, onReport }: Props) {
  const { lang, setLang, t } = useI18n()
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState(false)

  // Read the keyboard, copy the full report, open a GitHub issue with the summary
  // filled in. Copy happens before the new tab opens (a background tab can't write
  // the clipboard). The full report is too long for the issue URL, so it's pasted.
  const report = async () => {
    setBusy(true)
    setNote(t('settings.reportReading'))
    try {
      const r = await onReport()
      let copied = true
      try {
        await navigator.clipboard.writeText(r.full)
      } catch {
        copied = false
      }
      const body = [
        '**What happened**', '', '**Steps to reproduce**', '1. ', '',
        '**Keyboard serial** (sticker on the back): ', '',
        '**Report**', '```', r.summary, '```', '',
        copied
          ? '**Full report** (on your clipboard: paste it between the lines below)'
          : '**Full report**: attach the file from "Download report"',
        '```', '', '```',
      ].join('\n')
      window.open(
        `${ISSUE_URL}?labels=bug&title=${encodeURIComponent(r.title)}&body=${encodeURIComponent(body)}`,
        '_blank',
        'noopener',
      )
      setNote(copied ? t('settings.reportCopied') : t('settings.reportCopyFailed'))
    } finally {
      setBusy(false)
    }
  }

  const download = async () => {
    const r = await onReport()
    const url = URL.createObjectURL(new Blob([r.full], { type: 'text/plain' }))
    const a = document.createElement('a')
    a.href = url
    a.download = `ak820-report-${Date.now()}.txt`
    a.click()
    URL.revokeObjectURL(url)
  }

  const demoModel = settings.demoModel ?? 'ak820max-he'

  return (
    <div className="stack">
      <div className="panel__head">
        <h2>
          <SettingsIcon aria-hidden /> {t('settings.title')}
        </h2>
      </div>

      <div className="setting setting--stack">
        <div className="setting__text">
          <strong>{t('settings.language')}</strong>
          <span className="muted">{t('settings.languageDesc')}</span>
        </div>
        <div className="seg" role="radiogroup" aria-label={t('settings.language')}>
          <button type="button" role="radio" aria-checked={lang === 'en'} onClick={() => setLang('en')}>
            {t('settings.langEn')}
          </button>
          <button type="button" role="radio" aria-checked={lang === 'ru'} onClick={() => setLang('ru')}>
            {t('settings.langRu')}
          </button>
        </div>
      </div>

      <div className="setting setting--stack">
        <div className="setting__text">
          <strong>{t('settings.demoModel')}</strong>
          <span className="muted">{t('settings.demoModelDesc')}</span>
        </div>
        <div className="seg" role="radiogroup" aria-label={t('settings.demoModel')}>
          <button
            type="button"
            role="radio"
            aria-checked={demoModel === 'ak820max-he'}
            onClick={() => onChange({ ...settings, demoModel: 'ak820max-he' })}
          >
            {t('settings.demoAk820MaxHe')}
          </button>
          <button
            type="button"
            role="radio"
            aria-checked={demoModel === 'ak820'}
            onClick={() => onChange({ ...settings, demoModel: 'ak820' })}
          >
            {t('settings.demoAk820')}
          </button>
        </div>
      </div>

      <div className="setting">
        <div className="setting__text">
          <strong>{t('settings.captureToggle')}</strong>
          <span className="muted">{t('settings.captureToggleDesc')}</span>
        </div>
        <label className="toggle">
          <input
            type="checkbox"
            checked={Boolean(settings.enableCapture)}
            onChange={e => onChange({ ...settings, enableCapture: e.target.checked })}
          />
          <span className="toggle__track" aria-hidden />
          <span className="sr-only">{t('settings.captureToggle')}</span>
        </label>
      </div>

      <div className="setting">
        <div className="setting__text">
          <strong>{t('settings.showAllDevices')}</strong>
          <span className="muted">{t('settings.showAllDevicesDesc')}</span>
        </div>
        <label className="toggle">
          <input
            type="checkbox"
            checked={settings.showAllDevices}
            onChange={e => onChange({ ...settings, showAllDevices: e.target.checked })}
          />
          <span className="toggle__track" aria-hidden />
          <span className="sr-only">{t('settings.showAllDevices')}</span>
        </label>
      </div>

      <h3 className="section-label">{t('settings.protocolSection')}</h3>
      <div className="setting setting--stack">
        <div className="setting__text">
          <strong>{t('settings.protocolFamily')}</strong>
        </div>
        <select
          className="input input--sm"
          value={settings.protocolFamily}
          aria-label={t('settings.protocolFamily')}
          onChange={e => onChange({ ...settings, protocolFamily: e.target.value as ProtocolFamily })}
        >
          <option value="auto">{t('settings.protocolAuto')}</option>
          <option value="hfd">{t('settings.protocolHfd')}</option>
          <option value="evision">{t('settings.protocolEvision')}</option>
          <option value="sonix">{t('settings.protocolSonix')}</option>
        </select>
      </div>
      <div className="setting setting--stack">
        <div className="setting__text">
          <strong>{t('settings.reportIdMode')}</strong>
        </div>
        <div className="seg" role="radiogroup" aria-label={t('settings.reportIdMode')}>
          {(
            [
              ['auto', t('settings.reportIdAuto')],
              ['payload', t('settings.reportIdPayload')],
              ['native', t('settings.reportIdNative')],
            ] as const
          ).map(([val, label]) => (
            <button
              key={val}
              type="button"
              role="radio"
              aria-checked={settings.reportIdMode === val}
              onClick={() => onChange({ ...settings, reportIdMode: val as ReportIdMode })}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      <h3 className="section-label">{t('settings.dataSection')}</h3>
      <div className="setting">
        <div className="setting__text">
          <strong>{t('settings.clearAllTitle')}</strong>
          <span className="muted">{t('settings.clearAllDesc')}</span>
        </div>
        <button className="btn btn--danger" onClick={onReset}>
          <Trash2 aria-hidden /> {t('settings.clearAllBtn')}
        </button>
      </div>

      <h3 className="section-label">{t('settings.aboutSection')}</h3>
      <div className="setting">
        <div className="setting__text">
          <strong>{t('settings.aboutTitle', { version: __APP_VERSION__ })}</strong>
          <span className="muted">{t('settings.aboutDesc')}</span>
        </div>
        <a
          className="btn btn--outline"
          href={CHANGELOG_URL}
          target="_blank"
          rel="noopener noreferrer"
        >
          {t('settings.whatsNew')}
        </a>
      </div>
      <div className="setting">
        <div className="setting__text">
          <strong>{t('settings.reportTitle')}</strong>
          <span className="muted">{t('settings.reportDesc')}</span>
          {note && (
            <span className="muted report__note" aria-live="polite">
              {note}
            </span>
          )}
        </div>
        <div className="setting__actions">
          <button className="btn btn--outline" onClick={report} disabled={busy}>
            <Bug aria-hidden /> {busy ? t('settings.reportReading') : t('settings.reportBtn')}
          </button>
          <button className="btn btn--ghost btn--sm" onClick={download}>
            <Download aria-hidden /> {t('settings.downloadReport')}
          </button>
        </div>
      </div>
    </div>
  )
}
